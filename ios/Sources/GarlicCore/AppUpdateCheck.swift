import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

public struct AppBuildVersion:Comparable,Sendable {
    public let version:String
    public let build:Int
    private let components:[Int]
    public init?(version:String,build:Int) {
        let parts=version.split(separator:".",omittingEmptySubsequences:false)
        let numbers=parts.compactMap{part in part.utf8.allSatisfy{(48...57).contains($0)} ? Int(part) : nil}
        guard parts.count==3,numbers.count==3,build>0 else{return nil}
        self.version=numbers.map(String.init).joined(separator:".")
        self.components=numbers;self.build=build
    }
    public init?(artifact:String) {
        let prefix="GarlicTransfer-iOS-prototype-unsigned-v"
        guard artifact.hasPrefix(prefix) else{return nil}
        let fields=artifact.dropFirst(prefix.count).components(separatedBy:"-b")
        guard fields.count==2,fields[1].utf8.allSatisfy({(48...57).contains($0)}),let build=Int(fields[1]) else{return nil}
        self.init(version:fields[0],build:build)
    }
    public var ipaFilename:String {"GarlicTransfer-iOS-\(version).ipa"}
    public init?(ipaFilename:String,build:Int) {
        let prefix="GarlicTransfer-iOS-"
        guard ipaFilename.hasPrefix(prefix),ipaFilename.hasSuffix(".ipa") else{return nil}
        let version=String(ipaFilename.dropFirst(prefix.count).dropLast(4))
        self.init(version:version,build:build)
        guard self.ipaFilename==ipaFilename else{return nil}
    }
    public static func <(lhs:Self,rhs:Self)->Bool {
        if lhs.components != rhs.components {return lhs.components.lexicographicallyPrecedes(rhs.components)}
        return lhs.build<rhs.build
    }
}
public struct AvailableAppBuild:Sendable {
    public let version:AppBuildVersion
    public let runID:Int64
    public let artifactID:Int64
    public let digest:String?
    public let size:Int64
    public let assetName:String
    public let tag:String
    public var isPrerelease:Bool = false
    public var isActionsArtifact:Bool = false
    public var rawIPAArtifactID:Int64? = nil
    public var supportsDirectSigner:Bool {!isActionsArtifact || rawIPAArtifactID != nil}
    /// Actions build numbers increase independently of marketing version.
    /// Public releases retain semantic version ordering.
    public func isNewer(than installed:AppBuildVersion)->Bool {
        isActionsArtifact ? version.build > installed.build : version > installed
    }
    public var page:URL {
        if isActionsArtifact {return URL(string:"https://github.com/jxz4y/GarlicTransfer-iOS/actions/runs/\(runID)")!}
        return URL(string:"https://github.com/jxz4y/GarlicTransfer-iOS/releases/tag/\(tag)")!
    }
    public var downloadURL:URL {URL(string:"https://github.com/jxz4y/GarlicTransfer-iOS/releases/download/\(tag)/\(assetName)")!}
}
public enum InstalledReleaseStatus:Equatable,Sendable {
    case unknown, newerUnpublished, outdated, prerelease, devBuild, current
    public static func resolve(installed:AppBuildVersion?,latest:AvailableAppBuild?)->Self {
        guard let installed,let latest else{return .unknown}
        if latest.isNewer(than:installed) {return .outdated}
        if latest.isActionsArtifact {
            if latest.version.build < installed.build {return .newerUnpublished}
            return latest.version == installed ? .devBuild : .unknown
        }
        if latest.version<installed {return .newerUnpublished}
        return latest.isPrerelease ? .prerelease : .current
    }
}
private final class NoUpdateRedirect:NSObject,URLSessionTaskDelegate,@unchecked Sendable {
    func urlSession(_ session:URLSession,task:URLSessionTask,willPerformHTTPRedirection response:HTTPURLResponse,newRequest request:URLRequest,completionHandler:@escaping @Sendable(URLRequest?)->Void){completionHandler(nil)}
}
public enum AppUpdateCheck {
    /// Never display raw server response bodies, credentials, or request headers.
    public static func failureMessage(status:Int,stage:String,rateRemaining:String?,retryAfter:String?,secondaryLimit:Bool=false)->String {
        if status==429 || (status==403 && (rateRemaining=="0" || retryAfter != nil || secondaryLimit)) {
            return "GitHub rate limit reached (HTTP \(status), \(stage)). Try again later."
        }
        switch status {
        case 401:return "GitHub token rejected (HTTP 401). Replace the invalid or expired token."
        case 403:return "GitHub access forbidden (HTTP 403, \(stage)). Grant Actions read-only permission for jxz4y/GarlicTransfer-iOS."
        case 404:return "GitHub resource not found or private access denied (HTTP 404, \(stage)). Verify the token's resource owner, selected repository and Actions read permission."
        default:return "Update check failed (GitHub HTTP \(status), \(stage))."
        }
    }
    private struct APIError:Decodable {let message:String}
    private struct Release:Decodable {
        struct Asset:Decodable {
            let id:Int64
            let name:String
            let state:String
            let digest:String?
            let label:String?
            let size:Int64
        }
        let tag_name:String
        let draft:Bool
        let prerelease:Bool?
        let name:String?
        let assets:[Asset]
        var isPrerelease:Bool {
            prerelease == true || [name ?? "",tag_name].contains {
                $0.range(of:#"(?i)(?<![a-z])(alpha|beta)(?![a-z])"#,options:.regularExpression) != nil
            }
        }
    }
    /// Only accept release assets generated after the pre-public cleanup.
    public static func latestPublicBuild(_ data:Data)throws->AvailableAppBuild? {
        guard data.count<=4*1024*1024 else{throw WorkerError.invalid("Update list too large.")}
        let releases=try JSONDecoder().decode([Release].self,from:data)
        var best:AvailableAppBuild?
        var bestVersionTagged:AvailableAppBuild?
        for release in releases where !release.draft {
            if !release.tag_name.hasPrefix("ios-build-") {
                if let candidate=versionTaggedBuild(release),isPreferred(candidate,over:bestVersionTagged) {bestVersionTagged=candidate}
                continue
            }
            let suffix=release.tag_name.dropFirst("ios-build-".count)
            let fields=suffix.components(separatedBy:"-b")
            guard (1...2).contains(fields.count),let run=Int64(fields[0]),run>0,
                fields[0]==String(run) else{continue}
            let taggedBuild:Int?
            if fields.count==2 {
                guard let number=Int(fields[1]),number>=108,fields[1]==String(number) else{continue}
                taggedBuild=number
            } else {taggedBuild=nil}
            for asset in release.assets where asset.state=="uploaded" && asset.id>0 && asset.size>0 && asset.size<=128*1024*1024 {
                guard asset.name.hasSuffix(".ipa"),
                    let digest=asset.digest?.lowercased(),digest.range(of:"^sha256:[0-9a-f]{64}$",options:.regularExpression) != nil else{continue}
                let version:AppBuildVersion
                if let taggedBuild {
                    guard let parsed=AppBuildVersion(ipaFilename:asset.name,build:taggedBuild) else{continue}
                    version=parsed
                } else {
                    // Support previously published version/build filenames.
                    guard let parsed=AppBuildVersion(artifact:String(asset.name.dropLast(4))),parsed.build>=105,
                        asset.name=="GarlicTransfer-iOS-prototype-unsigned-v\(parsed.version)-b\(parsed.build).ipa" else{continue}
                    version=parsed
                }
                let candidate=AvailableAppBuild(version:version,runID:run,artifactID:asset.id,digest:digest,size:asset.size,assetName:asset.name,tag:release.tag_name,isPrerelease:release.isPrerelease)
                if isPreferred(candidate,over:best) {best=candidate}
            }
        }
        // A numbered public release starts the public version sequence. Older
        // development tags may have a higher marketing version and must not
        // supersede it. Retain the legacy channel only as a fallback.
        return bestVersionTagged ?? best
    }
    private static func isPreferred(_ candidate:AvailableAppBuild,over best:AvailableAppBuild?)->Bool {
        guard let best else{return true}
        return best.version<candidate.version ||
            (best.version==candidate.version && best.isPrerelease && !candidate.isPrerelease) ||
            (best.version==candidate.version && best.isPrerelease==candidate.isPrerelease && best.runID<candidate.runID)
    }
    private static func versionTaggedBuild(_ release:Release)->AvailableAppBuild? {
        let tag=release.tag_name
        guard tag.range(of:#"^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-beta\.[1-9][0-9]*)?$"#,options:.regularExpression) != nil else{return nil}
        let fields=tag.dropFirst().components(separatedBy:"-beta.")
        let isBeta=fields.count==2
        guard (release.prerelease == true)==isBeta else{return nil}
        let base="GarlicTransfer-iOS-\(fields[0])"
        let pattern=#"^SHA-256 checksum \(build ([1-9][0-9]*), run ([1-9][0-9]*)\)$"#
        var best:AvailableAppBuild?
        for checksum in release.assets where checksum.state=="uploaded" && checksum.id>0 && checksum.size>0 && checksum.size<=4096 {
            guard let label=checksum.label,label.range(of:pattern,options:.regularExpression) != nil else{continue}
            let metadata=label.dropFirst("SHA-256 checksum (build ".count).dropLast().components(separatedBy:", run ")
            guard metadata.count==2,let build=Int(metadata[0]),build>=108,let run=Int64(metadata[1]),run>0,
                  let version=AppBuildVersion(version:fields[0],build:build),version.version==fields[0] else{continue}
            let filename=String(checksum.name.dropLast(7))
            guard checksum.name==filename+".sha256",
                  filename==base+".ipa" || filename==base+"-b\(build).ipa",
                  release.assets.filter({$0.name==checksum.name && $0.state=="uploaded"}).count==1 else{continue}
            let assets=release.assets.filter{$0.name==filename && $0.state=="uploaded" && $0.id>0 && $0.size>0 && $0.size<=128*1024*1024}
            guard assets.count==1,let asset=assets.first,let digest=asset.digest?.lowercased(),
                  digest.range(of:"^sha256:[0-9a-f]{64}$",options:.regularExpression) != nil else{continue}
            let candidate=AvailableAppBuild(version:version,runID:run,artifactID:asset.id,digest:digest,size:asset.size,assetName:asset.name,tag:tag,isPrerelease:isBeta)
            if isPreferred(candidate,over:best) {best=candidate}
        }
        return best
    }
    public static func latest()async throws->AvailableAppBuild? {
        let config=URLSessionConfiguration.ephemeral
        OnlineNetworkSettings.apply(OnlineNetworkSettings.savedProxy,to:config)
        config.timeoutIntervalForRequest=15;config.timeoutIntervalForResource=30
        config.urlCache=nil;config.httpCookieStorage=nil;config.httpShouldSetCookies=false;config.urlCredentialStorage=nil
        let session=URLSession(configuration:config,delegate:NoUpdateRedirect(),delegateQueue:nil)
        defer{session.finishTasksAndInvalidate()}
        var req=URLRequest(url:URL(string:"https://api.github.com/repos/jxz4y/GarlicTransfer-iOS/releases?per_page=30")!)
        req.setValue("application/vnd.github+json",forHTTPHeaderField:"Accept")
        req.setValue("2022-11-28",forHTTPHeaderField:"X-GitHub-Api-Version")
        let (data,response)=try await session.data(for:req)
        guard let http=response as? HTTPURLResponse else{throw WorkerError.invalid("Invalid GitHub response")}
        if http.statusCode==404 {throw WorkerError.invalid("Public updates are not available yet.")}
        if http.statusCode==403 && http.value(forHTTPHeaderField:"X-RateLimit-Remaining")=="0" || http.statusCode==429 {
            throw WorkerError.invalid("GitHub rate limit reached. Try again later.")
        }
        guard http.statusCode==200 else{throw WorkerError.invalid("Public update check failed (HTTP \(http.statusCode)).")}
        return try latestPublicBuild(data)
    }
}


public enum PublicReleaseType:String,Hashable,Sendable {
    case stable, prerelease
}

public struct PublicPublishingDraft:Sendable {
    public let version:AppBuildVersion
    public let notes:String
    public let updateREADME:Bool
    public let previewMultipleBuilds:Bool
    public init?(version:String,build:String,notes:String,updateREADME:Bool,previewMultipleBuilds:Bool=false) {
        guard let n=Int(build),n>=108,n<=999999999,build==String(n),
              let parsed=AppBuildVersion(version:version,build:n),parsed.version==version,
              version.utf8.count<=29,notes.utf8.count<=4000,
              !notes.contains("<!--"),!notes.contains("-->") else{return nil}
        guard !previewMultipleBuilds || n>=110 else{return nil}
        self.version=parsed;self.notes=notes;self.updateREADME=updateREADME;self.previewMultipleBuilds=previewMultipleBuilds
    }
    public func inputs(type:PublicReleaseType,preview:Bool,prepare:Bool=false)->[String:String] {
        ["release_type":type.rawValue,"marketing_version":version.version,"build_number":String(version.build),
         "release_notes":notes,"update_readme":String(updateREADME),"preview_only":String(preview),
         "preview_multiple_builds":String(preview && previewMultipleBuilds && type == .stable),
         "prepare_public_build":String(prepare && !preview)]
    }
}

public enum ActionsBuildChannel:String,Hashable,Sendable {
    case main
    case candidate="release/public-candidate"
}

/// Optional authenticated Actions channel. The token is only used on api.github.com.
public enum ActionsUpdateCheck {
    private static let repo="jxz4y/GarlicTransfer-iOS"
    private struct Runs:Decodable {
        struct Run:Decodable {
            struct Repository:Decodable {let full_name:String}
            let id:Int64
            let head_sha:String
            let run_number:Int?
            let head_branch:String?
            let event:String?
            let conclusion:String?
            let head_repository:Repository?
        }
        let workflow_runs:[Run]
    }
    private struct Artifacts:Decodable {
        struct Artifact:Decodable {
            let id:Int64
            let name:String
            let size_in_bytes:Int64
            let expired:Bool
            let digest:String?
        }
        let artifacts:[Artifact]
    }
    public static func versionFromProject(_ data:Data,runNumber:Int?=nil)->AppBuildVersion? {
        guard data.count<=65536,let source=String(data:data,encoding:.utf8) else{return nil}
        func value(_ key:String)->String? {
            let matches=source.split(separator:"\n").map{$0.trimmingCharacters(in:.whitespacesAndNewlines)}.filter{$0.hasPrefix(key+":")}
            guard matches.count==1 else{return nil}
            return matches[0].dropFirst(key.count+1).trimmingCharacters(in:.whitespacesAndNewlines)
        }
        guard let version=value("MARKETING_VERSION"),let number=value("CURRENT_PROJECT_VERSION"),let build=Int(number),build>=108 else{return nil}
        // Older commits use the literal project build. New CI commits derive
        // the embedded number from the immutable workflow run number.
        if let rawOffset=value("GARLIC_CI_BUILD_OFFSET") {
            guard let offset=Int(rawOffset),offset>=0,let runNumber,runNumber>0 else{return nil}
            let (number,overflow)=offset.addingReportingOverflow(runNumber)
            guard !overflow,number>=build else{return nil}
            return AppBuildVersion(version:version,build:number)
        }
        return AppBuildVersion(version:version,build:build)
    }
    public static func artifactBuild(_ data:Data,version:AppBuildVersion,run:Int64)throws->AvailableAppBuild? {
        guard run>0,data.count<=4*1024*1024 else{throw WorkerError.invalid("Invalid Actions artifact list.")}
        let list=try JSONDecoder().decode(Artifacts.self,from:data)
        let name=String(version.ipaFilename.dropLast(4))
        for item in list.artifacts.sorted(by:{$0.id>$1.id}) where !item.expired && item.name==name && item.id>0 && item.size_in_bytes>0 && item.size_in_bytes<=128*1024*1024 {
            guard let digest=item.digest?.lowercased(),digest.range(of:"^sha256:[0-9a-f]{64}$",options:.regularExpression) != nil else{continue}
            // v7 archive:false names the artifact after the actual IPA.
            // Keep the ZIP ID/digest for older download and verification paths.
            let raw=list.artifacts.sorted(by:{$0.id>$1.id}).first {
                !$0.expired && $0.name==version.ipaFilename && $0.id>0 && $0.id != item.id &&
                $0.size_in_bytes>0 && $0.size_in_bytes<=128*1024*1024 &&
                $0.digest?.lowercased().range(of:"^sha256:[0-9a-f]{64}$",options:.regularExpression) != nil
            }
            return AvailableAppBuild(version:version,runID:run,artifactID:item.id,digest:digest,size:item.size_in_bytes,assetName:version.ipaFilename,tag:"",isPrerelease:true,isActionsArtifact:true,rawIPAArtifactID:raw?.id)
        }
        return nil
    }
    private static func session()->URLSession {
        let config=URLSessionConfiguration.ephemeral
        OnlineNetworkSettings.apply(OnlineNetworkSettings.savedProxy,to:config)
        config.timeoutIntervalForRequest=15;config.timeoutIntervalForResource=30
        config.urlCache=nil;config.httpCookieStorage=nil;config.httpShouldSetCookies=false;config.urlCredentialStorage=nil
        return URLSession(configuration:config,delegate:NoUpdateRedirect(),delegateQueue:nil)
    }
    private static func apiRequest(_ path:String,token:String)->URLRequest {
        var req=URLRequest(url:URL(string:"https://api.github.com/repos/\(repo)/\(path)")!)
        req.setValue("Bearer "+token,forHTTPHeaderField:"Authorization")
        req.setValue("application/vnd.github+json",forHTTPHeaderField:"Accept")
        req.setValue("2022-11-28",forHTTPHeaderField:"X-GitHub-Api-Version")
        return req
    }
    private static func dispatchRequest(workflow:String,inputs:[String:String],token:String,ref:String="main")throws->URLRequest {
        guard !token.isEmpty,token.utf8.count<=512,token.utf8.allSatisfy({(33...126).contains($0)}) else {
            throw WorkerError.invalid("Add a valid GitHub token.")
        }
        var req=apiRequest("actions/workflows/\(workflow)/dispatches",token:token)
        req.httpMethod="POST"
        req.setValue("application/json",forHTTPHeaderField:"Content-Type")
        req.httpBody=try JSONSerialization.data(withJSONObject:["ref":ref,"inputs":inputs])
        return req
    }
    public static func publicReleaseRequest(_ type:PublicReleaseType,token:String)throws->URLRequest {
        try dispatchRequest(workflow:"ios.yml",inputs:["release_type":type.rawValue],token:token)
    }
    // GitHub does not expose a fine-grained PAT's effective permissions via
    // the ordinary repository read endpoints. A separate dispatch-only,
    // no-job workflow verifies Actions write without building or publishing.
    public static func publishingPermissionRequest(token:String)throws->URLRequest {
        try dispatchRequest(workflow:"publishing-permission.yml",inputs:[:],token:token)
    }
    public static func canPublish(token:String)async throws->Bool {
        let req=try publishingPermissionRequest(token:token)
        let s=session()
        defer{s.invalidateAndCancel()}
        let (_,response)=try await s.data(for:req)
        guard let http=response as? HTTPURLResponse else{throw WorkerError.invalid("Invalid GitHub response.")}
        switch http.statusCode {
        case 200,204:return true
        case 401,404:return false
        case 403:
            if http.value(forHTTPHeaderField:"X-RateLimit-Remaining")=="0" || http.value(forHTTPHeaderField:"Retry-After") != nil {
                throw WorkerError.invalid("GitHub rate limit reached.")
            }
            return false
        default:throw WorkerError.invalid("Could not verify publishing access.")
        }
    }
    public static func publicReleaseRequest(_ type:PublicReleaseType,draft:PublicPublishingDraft,preview:Bool,prepare:Bool=false,token:String)throws->URLRequest {
        guard preview != prepare else {throw WorkerError.invalid("Choose preview or prepare. Live publishing is locked.")}
        return try dispatchRequest(workflow:"ios.yml",inputs:draft.inputs(type:type,preview:preview,prepare:prepare),token:token,ref:"release/public-candidate")
    }
    public static func dispatchPublicRelease(_ type:PublicReleaseType,draft:PublicPublishingDraft,preview:Bool,prepare:Bool=false,token:String)async throws {
        let req=try publicReleaseRequest(type,draft:draft,preview:preview,prepare:prepare,token:token)
        let s=session()
        defer{s.invalidateAndCancel()}
        let (_,response)=try await s.data(for:req)
        guard let http=response as? HTTPURLResponse else{throw WorkerError.invalid("Invalid GitHub response. Check Actions before retrying.")}
        switch http.statusCode {
        case 200,204:return
        case 401:throw WorkerError.invalid("Publishing token rejected. Check whether it has expired.")
        case 403,404:
            if http.value(forHTTPHeaderField:"X-RateLimit-Remaining")=="0" || http.value(forHTTPHeaderField:"Retry-After") != nil {
                throw WorkerError.invalid("GitHub rate limit reached. Check Actions before retrying.")
            }
            throw WorkerError.invalid("Publishing access denied. Grant Actions read and write access to GarlicTransfer-iOS.")
        case 422:throw WorkerError.invalid("GitHub rejected the release request. Check the workflow on main.")
        default:throw WorkerError.invalid("Could not confirm release request (HTTP \(http.statusCode)). Check Actions before retrying.")
        }
    }
    private static func check(_ response:URLResponse,stage:String)throws {
        guard let http=response as? HTTPURLResponse else{throw WorkerError.invalid("Invalid GitHub response.")}
        guard http.statusCode==200 else {
            throw WorkerError.invalid(AppUpdateCheck.failureMessage(status:http.statusCode,stage:stage,rateRemaining:http.value(forHTTPHeaderField:"X-RateLimit-Remaining"),retryAfter:http.value(forHTTPHeaderField:"Retry-After")))
        }
    }
    /// Public artifact readability alone is not developer authorization.
    public static func developerIdentityAllowed(login:String,repositoryMetadata:Data?)->Bool {
        let owner=repo.split(separator:"/").first.map(String.init) ?? ""
        guard !login.isEmpty else{return false}
        if login.lowercased()==owner.lowercased() {return true}
        struct Metadata:Decodable {
            struct Permissions:Decodable {let push:Bool?;let maintain:Bool?;let admin:Bool?}
            let full_name:String
            let permissions:Permissions?
        }
        guard let repositoryMetadata,repositoryMetadata.count<=1024*1024,
              let data=try? JSONDecoder().decode(Metadata.self,from:repositoryMetadata),
              data.full_name.lowercased()==repo.lowercased(),let permissions=data.permissions else{return false}
        return permissions.push==true || permissions.maintain==true || permissions.admin==true
    }
    /// Verify developer identity and Actions read access without dispatching.
    public static func verifyReadAccess(token:String)async throws {
        guard !token.isEmpty,token.utf8.count<=512,token.utf8.allSatisfy({(33...126).contains($0)}) else {
            throw WorkerError.invalid("Add a valid GitHub token.")
        }
        let s=session()
        defer{s.invalidateAndCancel()}
        var identity=apiRequest("actions/artifacts?per_page=1",token:token)
        identity.url=URL(string:"https://api.github.com/user")!
        let (user,response)=try await s.data(for:identity)
        try check(response,stage:"GitHub token verification")
        struct Identity:Decodable {let id:Int64;let login:String}
        guard user.count<=65536 else{throw WorkerError.invalid("GitHub token could not be verified.")}
        let account=try JSONDecoder().decode(Identity.self,from:user)
        guard account.id>0,!account.login.isEmpty else{throw WorkerError.invalid("GitHub token could not be verified.")}
        if !developerIdentityAllowed(login:account.login,repositoryMetadata:nil) {
            var request=apiRequest("",token:token)
            request.url=URL(string:"https://api.github.com/repos/\(repo)")!
            let (metadata,response)=try await s.data(for:request)
            try check(response,stage:"Developer repository access")
            guard developerIdentityAllowed(login:account.login,repositoryMetadata:metadata) else {
                throw WorkerError.invalid("This GitHub account is not authorized for developer tools.")
            }
        }
        let (data,access)=try await s.data(for:apiRequest("actions/artifacts?per_page=1",token:token))
        try check(access,stage:"Actions read access")
        struct ReadResponse:Decodable {let total_count:Int}
        guard data.count<=1024*1024,try JSONDecoder().decode(ReadResponse.self,from:data).total_count>=0 else {
            throw WorkerError.invalid("Actions read access could not be verified.")
        }
    }
    private struct ChangelogRelease:Decodable {
        let tag_name:String
        let draft:Bool
        let prerelease:Bool
        let published_at:String?
        let body:String?
    }
    private struct ChangelogCommit:Decodable {
        struct Commit:Decodable {let message:String}
        let sha:String
        let commit:Commit
    }
    private struct ChangelogComparison:Decodable {
        let status:String
        let total_commits:Int
        let commits:[ChangelogCommit]
    }
    public static func changelogSourceSHA(_ data:Data,version:String,type:PublicReleaseType)throws->String? {
        guard data.count<=4*1024*1024 else{throw WorkerError.invalid("Release history is too large. Enter notes manually.")}
        let releases=try JSONDecoder().decode([ChangelogRelease].self,from:data)
        guard releases.count<100 else{throw WorkerError.invalid("Release history is too large. Enter notes manually.")}
        func marker(_ body:String?)->String? {
            guard let body,let range=body.range(of:"<!-- garlic-source:[a-f0-9]{40} -->",options:.regularExpression) else{return nil}
            return String(body[range].dropFirst("<!-- garlic-source:".count).dropLast(" -->".count))
        }
        if type == .stable,let current=releases.first(where:{$0.tag_name=="v"+version}) {
            guard !current.draft,!current.prerelease else{throw WorkerError.invalid("Existing release requires manual review.")}
            return marker(current.body)
        }
        return releases.filter{!$0.draft && !$0.prerelease && marker($0.body) != nil}
            .max{($0.published_at ?? "") < ($1.published_at ?? "")}.flatMap{marker($0.body)}
    }
    public static func editableChangelog(_ messages:[String])->String {
        var notes=""
        for message in messages {
            let first=String(message.prefix{!$0.isNewline})
            guard !first.trimmingCharacters(in:.whitespacesAndNewlines).isEmpty,
                  first.range(of:#"^(docs|ci|chore|merge|test|build)(?:[(: ]|$)|\[skip ci\]|^Trigger (?:candidate|development) build"#,options:[.regularExpression,.caseInsensitive]) == nil else{continue}
            // Never let commit messages introduce hidden source markers.
            let safe=first.replacingOccurrences(of:"<!--",with:"").replacingOccurrences(of:"-->",with:"")
            let line=(notes.isEmpty ? "" : "\n")+"- "+safe
            if notes.utf8.count+line.utf8.count>4000 {
                // Keep valid Unicode and do not silently add partial bullets.
                if notes.isEmpty {
                    for character in line {
                        guard notes.utf8.count+String(character).utf8.count<=4000 else{break}
                        notes.append(character)
                    }
                }
                break
            }
            notes+=line
        }
        return notes.isEmpty ? "- Maintenance and stability improvements." : notes
    }
    public static func generateChangelog(version:String,type:PublicReleaseType,token:String)async throws->String {
        guard let parsed=AppBuildVersion(version:version,build:108),parsed.version==version,version.utf8.count<=29,
              !token.isEmpty,token.utf8.count<=512,token.utf8.allSatisfy({(33...126).contains($0)}) else {
            throw WorkerError.invalid("Enter a valid version and GitHub token.")
        }
        let s=session()
        defer{s.invalidateAndCancel()}
        func load(_ path:String)async throws->Data {
            let (data,response)=try await s.data(for:apiRequest(path,token:token))
            try check(response,stage:"Changelog")
            guard data.count<=4*1024*1024 else{throw WorkerError.invalid("Release history is too large. Enter notes manually.")}
            return data
        }
        let releaseData=try await load("releases?per_page=100")
        let previous=try changelogSourceSHA(releaseData,version:version,type:type)
        let recentData=try await load("commits?sha=release%2Fpublic-candidate&per_page=20")
        let recent=try JSONDecoder().decode([ChangelogCommit].self,from:recentData)
        guard let head=recent.first?.sha,head.range(of:"^[a-f0-9]{40}$",options:.regularExpression) != nil else {
            throw WorkerError.invalid("Could not identify the candidate source commit.")
        }
        let commits:[ChangelogCommit]
        if let previous {
            let data=try await load("compare/\(previous)...\(head)")
            let comparison=try JSONDecoder().decode(ChangelogComparison.self,from:data)
            guard ["ahead","identical"].contains(comparison.status),comparison.total_commits<=comparison.commits.count else {
                throw WorkerError.invalid("Incomplete or divergent commit comparison. Enter notes manually.")
            }
            commits=comparison.commits
        } else {commits=recent}
        return editableChangelog(commits.map{$0.commit.message})
    }
    public static func runsPath(channel:ActionsBuildChannel)->String {
        switch channel {
        case .main:return "actions/workflows/ios.yml/runs?branch=main&status=success&per_page=10"
        case .candidate:return "actions/workflows/ios.yml/runs?branch=release%2Fpublic-candidate&event=push&status=success&per_page=10"
        }
    }
    public static func latest(token:String,channel:ActionsBuildChannel = .main)async throws->AvailableAppBuild? {
        let s=session()
        defer{s.invalidateAndCancel()}
        let (data,response)=try await s.data(for:apiRequest(runsPath(channel:channel),token:token))
        try check(response,stage:"Actions runs")
        guard data.count<=4*1024*1024 else{throw WorkerError.invalid("Actions response too large.")}
        let runs=try JSONDecoder().decode(Runs.self,from:data)
        for run in runs.workflow_runs where run.id>0 && run.head_branch==channel.rawValue && run.conclusion=="success" && run.head_repository?.full_name.lowercased()==repo.lowercased() {
            // Prepared public IPAs have explicit, user-selected build numbers.
            // Only ordinary candidate push builds use the CI build sequence.
            if channel == .candidate && run.event != "push" {continue}
            try Task.checkCancellation()
            guard run.head_sha.range(of:"^[0-9a-f]{40}$",options:.regularExpression) != nil else{continue}
            let (artifacts,ar)=try await s.data(for:apiRequest("actions/runs/\(run.id)/artifacts?per_page=20",token:token))
            try check(ar,stage:"Actions artifacts")
            // The repository is public. Read the exact successful commit's version without sending the token.
            let url=URL(string:"https://raw.githubusercontent.com/\(repo)/\(run.head_sha)/project.yml")!
            let (project,pr)=try await s.data(from:url)
            guard (pr as? HTTPURLResponse)?.statusCode==200,let version=versionFromProject(project,runNumber:run.run_number) else{continue}
            if let build=try artifactBuild(artifacts,version:version,run:run.id) {return build}
        }
        return nil
    }
    public static func validatedStorageURL(_ location:String)throws->URL {
        guard let url=URL(string:location),url.scheme=="https",let host=url.host?.lowercased(),
              (host.hasSuffix(".blob.core.windows.net") || host.hasSuffix(".actions.githubusercontent.com") || host=="objects.githubusercontent.com"),
              url.user==nil,url.password==nil,url.fragment==nil,url.port==nil || url.port==443 else {
            throw WorkerError.invalid("Unsupported GitHub Actions storage address.")
        }
        return url
    }
    public static func rawIPAURL(build:AvailableAppBuild,token:String)async throws->URL {
        guard build.isActionsArtifact,let id=build.rawIPAArtifactID,id>0,id != build.artifactID,!token.isEmpty else {
            throw WorkerError.invalid("This Actions build has no raw IPA. Use Download IPA instead.")
        }
        // GitHub's download endpoint also returns the raw file for v7
        // archive:false artifacts. The bearer token stays on api.github.com.
        return try await artifactDownloadURL(id:id,token:token)
    }
    public static func archiveURL(build:AvailableAppBuild,token:String)async throws->URL {
        guard build.isActionsArtifact,build.artifactID>0,!token.isEmpty else{throw WorkerError.invalid("Add an Actions read-only token first.")}
        return try await artifactDownloadURL(id:build.artifactID,token:token)
    }
    private static func artifactDownloadURL(id:Int64,token:String)async throws->URL {
        let s=session()
        defer{s.invalidateAndCancel()}
        let (_,response)=try await s.data(for:apiRequest("actions/artifacts/\(id)/zip",token:token))
        guard let http=response as? HTTPURLResponse else{throw WorkerError.invalid("Invalid GitHub response.")}
        guard http.statusCode==302,let location=http.value(forHTTPHeaderField:"Location") else {
            throw WorkerError.invalid(AppUpdateCheck.failureMessage(status:http.statusCode,stage:"Actions download",rateRemaining:http.value(forHTTPHeaderField:"X-RateLimit-Remaining"),retryAfter:http.value(forHTTPHeaderField:"Retry-After")))
        }
        return try validatedStorageURL(location)
    }
}
