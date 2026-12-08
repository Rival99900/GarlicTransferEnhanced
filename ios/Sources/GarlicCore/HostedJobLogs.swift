import Foundation

// The upstream GarlicTransfer client reads job.logs as objects with a msg field.
struct HostedJobLog:Decodable,Sendable {
    let message:String?

    private enum CodingKeys:String,CodingKey {case msg}

    init(from decoder:Decoder)throws {
        let fields=try? decoder.container(keyedBy:CodingKeys.self)
        message=try? fields?.decode(String.self,forKey:.msg)
    }
}

actor HostedJobLogHistory {
    private var jobs:[String:Set<String>]=[:]
    private var recent:[String]=[]
    private static let jobLimit=16
    private static let lineLimit=512

    func additions(for job:Job,workerKey:String,entries:[HostedJobLog])->[String] {
        guard !entries.isEmpty else{return []}
        recent.removeAll{$0==job.job_id}
        recent.append(job.job_id)
        if recent.count>Self.jobLimit {jobs.removeValue(forKey:recent.removeFirst())}
        var seen=jobs[job.job_id] ?? []
        var output:[String]=[]
        for entry in entries {
            guard seen.count<Self.lineLimit else{break}
            guard let message=entry.message,!message.isEmpty else{continue}
            let safe=PrivacyText.redact(PrivacyText.redactCredentials(message,known:[workerKey,job.job_id,job.job_token ?? ""]))
            let redacted=safe.replacingOccurrences(of:#"(?i)\bsdimg_[A-Za-z0-9_.-]+"#,with:"[hidden]",options:.regularExpression)
            let line=String(redacted.unicodeScalars.filter {
                $0.properties.isWhitespace || ($0.properties.generalCategory != .control && $0.properties.generalCategory != .format)
            }).split(whereSeparator: \.isWhitespace).joined(separator:" ")
            let bounded=String(line.prefix(500))
            if !bounded.isEmpty,seen.insert(bounded).inserted {output.append(bounded)}
        }
        jobs[job.job_id]=seen
        return output
    }
}
