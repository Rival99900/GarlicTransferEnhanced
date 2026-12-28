import CryptoKit
import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

/// The backups of GarlicSaves (.gsbackup, "GS1!"), the same file as on PC and
/// Android: the size of a JSON header, the header (game, hash of the account,
/// name and size of each save), the saves, and the SHA-256 of all of it.
public enum CloudBundle {
    public static let limit:Int64=25_000_000_000
    private static let magic=Data("GS1!".utf8)
    private static let headerLimit=1024*1024
    private static let block=256*1024

    public struct Slot:Codable,Equatable,Sendable {
        public let name:String
        public let size:Int64
    }
    public struct Header:Codable,Equatable,Sendable {
        public let title:String
        public let owner:String
        public let files:[Slot]
    }

    public static func validTitle(_ title:String)->Bool {
        title.range(of:"^(PPSA|CUSA)[0-9]{5}$",options:.regularExpression) != nil
    }
    /// The desktop app writes an account as the console does; the worker of
    /// this app uses the same bytes in the opposite order.
    public static func owner(ofWorkerAccount account:String)->String? {
        AccountID.reversed(account).map{sha256($0)}
    }
    private static func sha256(_ text:String)->String {hex(SHA256.hash(data:Data(text.lowercased().utf8)))}
    private static func hex<Bytes:Sequence>(_ bytes:Bytes)->String where Bytes.Element==UInt8 {bytes.map{String(format:"%02x",$0)}.joined()}

    /// A name that stays in its folder, on every system.
    public static func safeName(_ name:String)->Bool {
        !name.isEmpty && name.utf8.count<=255 && !name.hasPrefix(".") && !name.hasSuffix(".") && !name.hasSuffix(" ") &&
            !name.unicodeScalars.contains{$0.value<32 || "/\\:*?\"<>|".unicodeScalars.contains($0)}
    }
    /// "Astro Bot - PPSA21567.gsbackup", as GarlicSaves shows it.
    public static func backupName(title:String,game:String?)->String {
        let plain=String((game ?? "").unicodeScalars.map{$0.value<32 || "/\\:*?\"<>|".unicodeScalars.contains($0) ? " " : Character($0)})
        let words=plain.split(separator:" ").joined(separator:" ").prefix(80).trimmingCharacters(in:.whitespaces)
        return words.isEmpty ? title+".gsbackup" : words+" - "+title+".gsbackup"
    }
    private static func check(_ header:Header)throws->Int64 {
        guard !header.files.isEmpty,header.files.count<=2048 else{throw WorkerError.invalid("Invalid number of backup files.")}
        var names=Set<String>(),total:Int64=0
        for file in header.files {
            guard safeName(file.name),names.insert(file.name.lowercased()).inserted,file.size>0,file.size<=limit-total else{throw WorkerError.invalid("Invalid backup name or size.")}
            total+=file.size
        }
        return total
    }
    private static func bigEndian(_ value:Int)->Data {withUnsafeBytes(of:UInt32(value).bigEndian){Data($0)}}

    public static func pack(account:String,title:String,files:[(name:String,url:URL)],to target:URL)throws {
        guard validTitle(title),let owner=owner(ofWorkerAccount:account) else{throw WorkerError.invalid("Select saves from a recognized account and game.")}
        let slots=try files.map{file in Slot(name:file.name,size:Int64(try file.url.resourceValues(forKeys:[.fileSizeKey]).fileSize ?? 0))}
        let header=Header(title:title,owner:owner,files:slots)
        let total=try check(header)
        let text=try JSONEncoder().encode(header)
        guard text.count<=headerLimit,total+Int64(text.count)+40<=limit else{throw WorkerError.invalid("This backup exceeds the 25 GB limit.")}
        guard FileManager.default.createFile(atPath:target.path,contents:nil) else{throw WorkerError.invalid("Could not write the backup.")}
        let output=try FileHandle(forWritingTo:target)
        defer{try? output.close()}
        var hash=SHA256()
        for bytes in [magic+bigEndian(text.count),text] {hash.update(data:bytes);try output.write(contentsOf:bytes)}
        for (file,slot) in zip(files,slots) {
            let input=try FileHandle(forReadingFrom:file.url)
            defer{try? input.close()}
            try copy(input,to:output,size:slot.size,hash:&hash)
        }
        try output.write(contentsOf:Data(hash.finalize()))
    }
    private static func copy(_ input:FileHandle,to output:FileHandle,size:Int64,hash:inout SHA256)throws {
        var left=size
        while left>0 {
            try Task.checkCancellation()
            let bytes=try exactly(input,Int(min(left,Int64(block))))
            hash.update(data:bytes)
            try output.write(contentsOf:bytes)
            left-=Int64(bytes.count)
        }
    }
    private static func exactly(_ input:FileHandle,_ count:Int)throws->Data {
        var bytes=Data()
        while bytes.count<count {
            guard let more=try input.read(upToCount:count-bytes.count),!more.isEmpty else{throw WorkerError.invalid("This file is not a GarlicTransfer backup.")}
            bytes.append(more)
        }
        return bytes
    }
    /// Writes the saves of a backup of `title` in `folder`: the account it was made for, among `accounts`, and the files.
    public static func unpack(_ file:URL,accounts:[String],title:String,into folder:URL)throws->(account:String,files:[URL]) {
        let input=try FileHandle(forReadingFrom:file)
        defer{try? input.close()}
        let start=try exactly(input,8)
        let length=start.dropFirst(4).reduce(0){$0<<8 | Int($1)}
        guard start.prefix(4)==magic,(1...headerLimit).contains(length) else{throw WorkerError.invalid("This file is not a GarlicTransfer backup.")}
        let text=try exactly(input,length)
        guard let header=try? JSONDecoder().decode(Header.self,from:text) else{throw WorkerError.invalid("This file is not a GarlicTransfer backup.")}
        guard header.title==title,let account=accounts.first(where:{owner(ofWorkerAccount:$0)==header.owner}) else{throw WorkerError.invalid("This backup belongs to another game or PS5 account.")}
        let size=Int64(try file.resourceValues(forKeys:[.fileSizeKey]).fileSize ?? 0)
        guard try check(header)+Int64(length)+40==size else{throw WorkerError.invalid("Incorrect backup length.")}
        var hash=SHA256()
        hash.update(data:start);hash.update(data:text)
        var written:[URL]=[]
        do {
            for slot in header.files {
                let target=folder.appendingPathComponent(slot.name)
                guard FileManager.default.createFile(atPath:target.path,contents:nil) else{throw WorkerError.invalid("Could not write the backup.")}
                written.append(target)
                let output=try FileHandle(forWritingTo:target)
                defer{try? output.close()}
                try copy(input,to:output,size:slot.size,hash:&hash)
            }
            guard try exactly(input,32)==Data(hash.finalize()) else{throw WorkerError.invalid("Backup integrity check failed.")}
        } catch {
            for url in written {try? FileManager.default.removeItem(at:url)}
            throw error
        }
        return (account,written)
    }
}

public struct CloudBackup:Identifiable,Equatable,Sendable {
    public let id:String
    public let name:String
    public let title:String
    public let size:Int64
    public let created:String
    public let ready:Bool
    /// Made by the app for a PS5 game: the others are only saved as a file.
    public var restorable:Bool {name.hasSuffix(".gsbackup") && title.hasPrefix("PPSA") && CloudBundle.validTitle(title)}
}

/// What the app shows of the cloud: a reason, always.
public enum CloudState:Equatable,Sendable {
    case loading,signedOut,otherServer
    /// GarlicSaves knows no cloud for this installation.
    case missing
    case refused(String),failed(String)
    case ready(member:Bool,used:Int64,backups:[CloudBackup])
}

/// GarlicSaves never sends the key of this installation to another address.
private final class NoRedirect:NSObject,URLSessionTaskDelegate,@unchecked Sendable {
    func urlSession(_ session:URLSession,task:URLSessionTask,willPerformHTTPRedirection response:HTTPURLResponse,newRequest request:URLRequest,completionHandler:@escaping (URLRequest?)->Void) {completionHandler(nil)}
}

/// The cloud backups of GarlicSaves, with the key of this installation.
public final class CloudClient:Sendable {
    private struct Refusal:Error {let message:String}
    /// Supporters can be sent from one address to the other.
    private static let hosts=["https://garlicsaves.com","https://supporter.garlicsaves.com"]
    private static let part:Int64=32*1024*1024
    private let origin:String,key:String,installation:String,session:URLSession

    public init?(origin:URL,credentials:Credentials?) {
        let address=Self.address(origin)
        guard let credentials,Self.hosts.contains(address),!credentials.worker_key.isEmpty,!credentials.installation_id.isEmpty else{return nil}
        self.origin=address;key=credentials.worker_key;installation=credentials.installation_id
        let config=URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest=60;config.httpCookieStorage=nil;config.urlCache=nil
        session=URLSession(configuration:config,delegate:NoRedirect(),delegateQueue:nil)
    }
    deinit {session.invalidateAndCancel()}

    private static func address(_ url:URL)->String {
        (url.scheme ?? "").lowercased()+"://"+(url.host ?? "").lowercased()+(url.port.map{":\($0)"} ?? "")
    }
    public static func state(origin:URL,credentials:Credentials?)async->CloudState {
        guard let client=CloudClient(origin:origin,credentials:credentials) else {
            guard let credentials,!credentials.worker_key.isEmpty else{return .signedOut}
            return hosts.contains(address(origin)) ? .refused("") : .otherServer
        }
        do {return try await client.request("list",nil).map(read) ?? .missing}
        catch let refusal as Refusal {return .refused(refusal.message)}
        catch {return .failed(error.localizedDescription)}
    }
    static func read(_ answer:[String:Any])->CloudState {
        func number(_ value:Any?)->Int64 {(value as? NSNumber)?.int64Value ?? (value as? String).flatMap{Int64($0)} ?? 0}
        let backups=(answer["backups"] as? [[String:Any]] ?? []).compactMap {item->CloudBackup? in
            guard let id=item["id"] as? String,validID(id) else{return nil}
            return CloudBackup(id:id,name:item["name"] as? String ?? "",title:item["title_id"] as? String ?? "",size:number(item["size_bytes"]),created:item["created_at"] as? String ?? "",ready:item["state"] as? String=="ready")
        }
        return .ready(member:answer["write"] as? Bool==true,used:backups.reduce(0){$0+$1.size},backups:backups)
    }
    private static func validID(_ id:String)->Bool {id.range(of:"^[0-9a-f]{32}$",options:.regularExpression) != nil}
    /// The storage of GarlicSaves only, and the file that was asked for.
    static func storageURL(_ address:String,id:String)throws->URL {
        guard let url=URL(string:address),url.scheme=="https",url.port==nil,url.user==nil,url.password==nil,let host=url.host,
              host.hasPrefix("garlicsaves-backups"),host.hasSuffix(".linodeobjects.com"),url.lastPathComponent==id else{throw WorkerError.invalid("Invalid cloud storage address.")}
        return url
    }
    private func send(_ request:URLRequest)async throws->(Data,HTTPURLResponse) {
        let (data,response)=try await session.data(for:request)
        guard let http=response as? HTTPURLResponse else{throw WorkerError.invalid("Could not reach GarlicSaves.")}
        return (data,http)
    }
    /// nil: GarlicSaves does not know this page for this installation.
    private func request(_ action:String,_ body:[String:Any]?)async throws->[String:Any]? {
        let path="/api/v1/cloud/"+action
        var url=URL(string:origin+path)!
        for attempt in 0...1 {
            var request=URLRequest(url:url)
            request.setValue(key,forHTTPHeaderField:"X-Worker-Key")
            request.setValue(installation,forHTTPHeaderField:"X-Installation-Id")
            request.setValue("no-store",forHTTPHeaderField:"Cache-Control")
            request.setValue("application/json",forHTTPHeaderField:"Accept")
            if let body {
                request.httpMethod="POST"
                request.setValue("application/json",forHTTPHeaderField:"Content-Type")
                request.httpBody=try JSONSerialization.data(withJSONObject:body)
            }
            let (data,http)=try await send(request)
            if attempt==0,[301,302,303,307,308].contains(http.statusCode),let next=http.value(forHTTPHeaderField:"Location").flatMap({URL(string:$0,relativeTo:url)?.absoluteURL}),
               Self.hosts.contains(Self.address(next)),next.path==path {
                url=next
                continue
            }
            if http.statusCode==404,body==nil {return nil}
            let answer=try? JSONSerialization.jsonObject(with:data) as? [String:Any]
            guard (200...299).contains(http.statusCode),let answer else {
                let message=(answer?["error"] as? String).flatMap{$0.isEmpty ? nil : $0} ?? "Cloud backup unavailable (HTTP \(http.statusCode))."
                if [401,403].contains(http.statusCode) {throw Refusal(message:message)}
                throw WorkerError.invalid(message)
            }
            return answer
        }
        throw WorkerError.invalid("Could not reach GarlicSaves.")
    }
    private func act(_ action:String,_ body:[String:Any])async throws->[String:Any] {
        do {return try await request(action,body) ?? [:]}
        catch let refusal as Refusal {throw WorkerError.invalid(refusal.message)}
    }
    public func delete(_ id:String)async throws {
        guard Self.validID(id) else{throw WorkerError.invalid("Choose a backup first.")}
        _ = try await act("delete",["id":id])
    }
    public func upload(_ file:URL,name:String,title:String,progress:@Sendable (Double)async->Void)async throws {
        let size=Int64(try file.resourceValues(forKeys:[.fileSizeKey]).fileSize ?? 0)
        guard (1...CloudBundle.limit).contains(size) else{throw WorkerError.invalid("Choose a backup between 1 byte and 25 GB.")}
        let plan=try await act("start",["name":name,"title_id":title,"size":size])
        guard let id=plan["id"] as? String,Self.validID(id) else{throw WorkerError.invalid("Invalid upload plan.")}
        do {
            guard let links=plan["urls"] as? [String],(plan["part_size"] as? NSNumber)?.int64Value==Self.part,Int64(links.count)==(size+Self.part-1)/Self.part else{throw WorkerError.invalid("Invalid upload plan.")}
            let input=try FileHandle(forReadingFrom:file)
            defer{try? input.close()}
            var sent:Int64=0
            for link in links {
                let count=Int(min(size-sent,Self.part))
                var part=Data()
                while part.count<count {
                    guard let more=try input.read(upToCount:count-part.count),!more.isEmpty else{throw WorkerError.invalid("Incorrect backup length.")}
                    part.append(more)
                }
                try await put(part,to:try Self.storageURL(link,id:id))
                sent+=Int64(count)
                await progress(Double(sent)/Double(size))
            }
            _ = try await act("finish",["id":id])
        } catch {
            // Also after a cancellation: an unfinished upload takes space.
            let client=self
            await Task.detached{try? await client.delete(id)}.value
            throw error
        }
    }
    private func put(_ part:Data,to url:URL)async throws {
        var request=URLRequest(url:url)
        request.httpMethod="PUT";request.timeoutInterval=300;request.httpBody=part
        for attempt in 1...3 {
            try Task.checkCancellation()
            if let (_,http)=try? await send(request),(200...299).contains(http.statusCode) {return}
            // A short cut of the connection gets time to come back.
            if attempt<3 {try await Task.sleep(nanoseconds:UInt64(attempt)*2_000_000_000)}
        }
        throw WorkerError.invalid("Could not upload this backup. Check your connection and try again.")
    }
    public func download(_ backup:CloudBackup,to target:URL)async throws {
        guard (1...CloudBundle.limit).contains(backup.size),Self.validID(backup.id) else{throw WorkerError.invalid("Invalid backup size.")}
        let answer=try await act("download",["id":backup.id])
        var request=URLRequest(url:try Self.storageURL(answer["url"] as? String ?? "",id:backup.id))
        request.timeoutInterval=120
        let (file,response)=try await session.download(for:request)
        defer{try? FileManager.default.removeItem(at:file)}
        guard let http=response as? HTTPURLResponse,(200...299).contains(http.statusCode) else{throw WorkerError.invalid("Could not download the cloud backup.")}
        guard Int64(try file.resourceValues(forKeys:[.fileSizeKey]).fileSize ?? 0)==backup.size else{throw WorkerError.invalid("Incomplete cloud backup.")}
        try? FileManager.default.removeItem(at:target)
        try FileManager.default.moveItem(at:file,to:target)
    }
}
