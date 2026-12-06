import Foundation

/// Progress derives from the persisted batch, not the lifetime of a worker task.
public struct QueueBatchProgress:Equatable,Sendable {
    public let done:Int
    public let total:Int
    public var isComplete:Bool {total>0 && done==total}
    public init(phases:[String]) {
        total=phases.count
        done=phases.filter{$0=="done"}.count
    }
}

public enum QueueProcessingMode:String,CaseIterable,Sendable {
    case standard="Standard",fast="Fast"
    public var jobLimit:Int {self == .fast ? 2 : 1}
    public static func accountDefault(priority:Bool)->Self {priority ? .fast : .standard}
    public static func preferred(priority:Bool,manual:Self?)->Self {manual ?? accountDefault(priority:priority)}
}

/// Aggregate load estimate, not worker occupancy. Use hysteresis so a
/// fluctuating queue cannot repeatedly enable and disable Fast mode.
public enum ServerLoadPolicy {
    public static func congested(queued:Int,workers:Int,previouslyCongested:Bool)->Bool {
        guard queued>=0,workers>0 else{return true}
        let ratio=Double(queued)/Double(workers)
        return previouslyCongested ? ratio>0.25 : ratio>=0.50
    }
    public static func allowsFast(priority:Bool,congested:Bool,statsAvailable:Bool,developerOverride:Bool=false)->Bool {
        priority || developerOverride || (statsAvailable && !congested)
    }
    public static func fresh(timestamp:Date,now:Date)->Bool {
        let age=now.timeIntervalSince(timestamp)
        return age >= -60 && age <= 600
    }
}

/// Prefer already accepted jobs, and never add new work above the selected
/// window size. Submissions within a window are serialized.
public enum QueueWindow {
    /// Fill only open slots, including accepted jobs that are not currently
    /// being polled. Never submit another POST while one is in flight.
    public static func next<ID:Hashable>(known:[ID],pending:[ID],active:Set<ID>,submitting:ID?,limit:Int,allowNew:Bool=true)->ID? {
        let capacity=max(1,min(2,limit))
        guard active.count+(submitting == nil ? 0 : 1)<capacity else{return nil}
        if let id=known.first(where:{!active.contains($0) && $0 != submitting}) {return id}
        guard allowNew,submitting==nil,Set(known).count<capacity else{return nil}
        return pending.first(where:{!active.contains($0) && !known.contains($0)})
    }
    public static func select<ID:Hashable>(known:[ID],pending:[ID],limit:Int)->[ID] {
        var seen=Set<ID>()
        return Array((known+pending).filter{seen.insert($0).inserted}.prefix(max(1,min(2,limit))))
    }
}

/// Only a confirmed HTTP 429 is eligible for a delayed submission retry.
public struct WorkerSubmissionRateLimit:LocalizedError,Sendable {
    public let retryAfter:TimeInterval
    public init(header:String?,now:Date=Date()) {
        retryAfter=RetryPolicy.delay(attempt:0,retryAfter:header ?? "60",now:now)
    }
    public var errorDescription:String? {
        "GarlicSaves job rate limit reached. Wait before resuming. Accepted jobs are preserved."
    }
}

public struct AdaptiveQueuePolicy:Sendable {
    public private(set) var limit:Int
    public private(set) var gatewayFailures=0
    public private(set) var rateLimits=0
    public init(mode:QueueProcessingMode) {limit=mode.jobLimit}
    public mutating func noteGateway(_ status:Int)->Bool {
        guard [502,503,504].contains(status) else{return false}
        gatewayFailures+=1
        if gatewayFailures>=2 && limit>1 {limit=1;return true}
        return false
    }
    public mutating func noteRateLimit()->Bool {
        rateLimits+=1;limit=1
        return rateLimits==1
    }
}

public enum QueueRecovery {
    public static func isUnconfirmed(phase:String,hasJob:Bool)->Bool {
        phase=="submitting" && !hasJob
    }
    public static func blocksNewSubmissions(phase:String,hasJob:Bool)->Bool {
        isUnconfirmed(phase:phase,hasJob:hasJob) || phase=="failed"
    }
    public static func canRetryFailed(phase:String,hasJob:Bool,hasOutput:Bool)->Bool {
        phase=="failed" && hasJob && !hasOutput
    }
    public static func canRemoveLocally(phase:String,hasOutput:Bool,hasDependents:Bool)->Bool {
        ["pending","known","submitting","failed","local-interrupted"].contains(phase) && !hasOutput && !hasDependents
    }
}

/// Experimental remote decrypt batches are bounded by the current iOS archive
/// ceiling, not the worker's maximum number of images.
public enum BatchDecryptPolicy {
    public static let maxCount=8
    public static let maxBytes=128*1024*1024
    public struct Input:Sendable {
        public let id:UUID
        public let group:String
        public let name:String
        public let size:Int
        public init(id:UUID,group:String,name:String,size:Int) {self.id=id;self.group=group;self.name=name;self.size=size}
    }
    public static func safeName(_ name:String)->Bool {
        name.range(of:#"^sdimg_[A-Za-z0-9_-][A-Za-z0-9_.-]{0,119}$"#,options:.regularExpression) != nil &&
        !name.lowercased().hasSuffix(".zip")
    }
    public static func select(_ inputs:[Input],starting id:UUID)->[UUID] {
        guard let first=inputs.first(where:{$0.id==id}),safeName(first.name),first.size>4096,first.size<=maxBytes-1024 else{return [id]}
        var chosen=[first.id],names=Set([first.name.lowercased()]),total=first.size+1024
        for input in inputs where input.id != id && input.group==first.group {
            guard chosen.count<maxCount else{break}
            let name=input.name.lowercased()
            guard safeName(input.name),input.size>4096,input.size<=maxBytes-total-1024,
                  !names.contains(name),!names.contains(name+".bin"),
                  !(name.hasSuffix(".bin") && names.contains(String(name.dropLast(4)))) else{continue}
            names.insert(name);chosen.append(input.id);total+=input.size+1024
        }
        return chosen
    }
    public static func validateReturnedNames(expected:[String],actual:[String])throws {
        guard !expected.isEmpty,expected.count==Set(expected).count,actual.count==expected.count,Set(expected)==Set(actual) else {
            throw WorkerError.invalid("Batch returned missing or unexpected save folders. Accepted job retained; originals are unchanged.")
        }
    }
}

/// Client-side groups only: encryption continues to submit exactly one
/// complete save root per job. Never combine roots into a shared image.
public enum EncryptionQueueGrouping {
    /// Experimental encryption only; decrypt/resign retain their existing ceiling.
    public static let experimentalMaxCount=9
    public struct Entry:Sendable {
        public let id:UUID
        public let account:String
        public init(id:UUID,account:String) {self.id=id;self.account=account}
    }
    public static func groups(_ entries:[Entry])->[[UUID]] {
        var groups:[[UUID]]=[],accounts:[String]=[],seen=Set<UUID>()
        for entry in entries where seen.insert(entry.id).inserted {
            let account=entry.account.lowercased()
            if AccountID.valid(account),let index=accounts.indices.last(where:{
                accounts[$0]==account && groups[$0].count<BatchDecryptPolicy.maxCount
            }) {
                groups[index].append(entry.id)
            } else {
                groups.append([entry.id])
                accounts.append(AccountID.valid(account) ? account : "")
            }
        }
        return groups
    }
}

// Preserve the legacy selection at migration; never silently fall back to the other backend.
public enum TransferOraclePolicy {
    public static func initialChoice(saved:Bool?,legacyLocal:Bool)->Bool {saved ?? legacyLocal}
    public static func ready(local:Bool,localConfigured:Bool,remoteAuthorized:Bool)->Bool {
        local ? localConfigured : remoteAuthorized
    }
}
