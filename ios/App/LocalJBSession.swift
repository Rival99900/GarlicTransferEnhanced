import Foundation
import Dispatch
import Darwin
import CryptoKit
import GarlicCore

struct LocalJBConfiguration:Equatable,Sendable {
    let ip:String
    let hostID:String
    let manual:Bool
    let limit:String
    let loaderPort:UInt16
    let autoDeploy:Bool
    var experimental:Bool=false
    static var saved:Self? {
        let d=UserDefaults.standard
        let ip=d.string(forKey:"localJBWorkerIP") ?? "",host=d.string(forKey:"localJBWorkerHostID") ?? ""
        let limit=d.string(forKey:"maximumJBFirmware") ?? JBFirmware.defaultLimit
        let manual=d.bool(forKey:"localJBWorkerManual")
        guard let peer=IPv4DiscoveryScope.parse(ip),IPv4DiscoveryScope.isPrivate(peer),manual || !host.isEmpty,
              JBFirmware.eligible(d.string(forKey:"localJBWorkerFirmware") ?? "",limit:limit) else{return nil}
        let port=d.object(forKey:"localJBLoaderPort")==nil ? 9021 : d.integer(forKey:"localJBLoaderPort")
        guard let loader=UInt16(exactly:port),loader>0 else{return nil}
        return Self(ip:ip,hostID:host,manual:manual,limit:limit,loaderPort:loader,autoDeploy:d.object(forKey:"localJBAutoDeploy") as? Bool ?? true,experimental:(d.object(forKey:"localJBExperimentalHelper") as? Bool ?? true) && LocalJBSession.experimentalAvailable)
    }
}
private enum LocalConnectError:LocalizedError {
    case refused(UInt16), transient(UInt16,Int32)
    var errorDescription:String? {switch self {
    case .refused(let port):return "Local PS5 port \(port) is not listening."
    case .transient(let port,let code):return "Local PS5 port \(port): \(String(cString:strerror(code))) (errno \(code))."
    }}
    static func transport(_ port:UInt16,_ code:Int32)->Error {
        if code==ECONNREFUSED {return Self.refused(port)}
        if [EHOSTDOWN,EHOSTUNREACH,ENETUNREACH,ETIMEDOUT].contains(code) {return Self.transient(port,code)}
        return NativePairing.error("Local connect port \(port)",code)
    }
}
struct LocalJBPortResult:Identifiable,Sendable {
    let port:UInt16
    let service:String
    let passed:Bool
    let detail:String
    var firmware:String?=nil
    var helperVersion:String?=nil
    var id:String {"\(port)-\(service)"}
}
final class LocalJBSession:@unchecked Sendable {
    private struct ExperimentalManifest:Decodable {
        let version:String,bytes:Int,sha256:String
    }
    static var experimentalAvailable:Bool {
        (try? experimentalHelperBytes()) != nil
    }
    private static func experimentalHelperBytes()throws->Data {
        guard let url=Bundle.main.url(forResource:"garlic-local-worker-experimental",withExtension:"elf"),
              let manifestURL=Bundle.main.url(forResource:"garlic-local-worker-experimental",withExtension:"json") else{throw WorkerError.invalid("Experimental helper is not included in this build.")}
        let manifest=try JSONDecoder().decode(ExperimentalManifest.self,from:Data(contentsOf:manifestURL))
        let bytes=try Data(contentsOf:url)
        let hash=SHA256.hash(data:bytes).map{String(format:"%02x",$0)}.joined()
        guard manifest.version=="v1.7.5-local-ios2",bytes.count==manifest.bytes,(4096...2*1024*1024).contains(bytes.count),bytes.starts(with:[0x7f,0x45,0x4c,0x46]),hash==manifest.sha256 else{throw WorkerError.invalid("Experimental helper integrity check failed.")}
        return bytes
    }
    private static func reportedFirmware(_ hello:[String:Any])->String? {
        guard let raw=hello["firmware"] as? String,raw.utf8.count<=5,let version=JBFirmware(raw),version.description==raw else{return nil}
        return version.description
    }
    private static func reportedVersion(_ hello:[String:Any])->String? {
        guard let raw=hello["helper_version"] as? String,!raw.isEmpty,raw.utf8.count<=48,
              raw.utf8.allSatisfy({(48...57).contains($0)||(65...90).contains($0)||(97...122).contains($0)||$0==45||$0==46||$0==95}) else{return nil}
        return raw
    }
    static func bundledHelperStatus(experimental:Bool=false) -> (Bool,String) {
        do {
            _ = try experimental ? experimentalHelperBytes() : bundledHelperBytes()
            return (true,experimental ? "Experimental helper manifest and SHA-256 match" : "Bundled helper size and SHA-256 match")
        } catch {return (false,error.localizedDescription)}
    }
    private static func bundledHelperBytes() throws -> Data {
        guard let url=Bundle.main.url(forResource:"garlic-local-worker",withExtension:"elf") else{throw WorkerError.invalid("Local helper is missing from this build.")}
        let bytes=try Data(contentsOf:url)
        let hash=SHA256.hash(data:bytes).map{String(format:"%02x",$0)}.joined()
        guard bytes.count==230672,hash=="69d553d2c24a9152bfed9e7dcdb843c85ff63748043f7f60aaf5b41e08740f4d" else{throw WorkerError.invalid("Local helper checksum mismatch.")}
        return bytes
    }
    // Discovery never sends jobs, keys, save data or payloads.
    // Only a valid PS5 worker greeting counts; an open TCP socket alone does not.
    static func discoverWorkers(manualIP:String?,cachedIP:String?,sonyIPs:[String])throws->(addresses:[String],attempted:Int,firmwares:[String:String]) {
        let (local,mask)=try LANDiscovery.wifi()
        let manual=manualIP.flatMap(IPv4DiscoveryScope.parse)
        if manualIP != nil && manual == nil {throw WorkerError.invalid("Enter a valid PS5 IPv4 address.")}
        let targets=IPv4DiscoveryScope.workerTargets(local:local,mask:mask,manual:manual,preferred:cachedIP.flatMap(IPv4DiscoveryScope.parse),discovered:sonyIPs.compactMap(IPv4DiscoveryScope.parse))
        guard !targets.isEmpty else{throw WorkerError.invalid("No eligible private Wi-Fi addresses to check.")}
        let lanes=min(16,targets.count)
        let lock=NSLock()
        var matches:[UInt32]=[]
        var firmwares:[String:String]=[:]
        DispatchQueue.concurrentPerform(iterations:lanes){lane in
            for index in stride(from:lane,to:targets.count,by:lanes) {
                let target=targets[index]
                let ip=IPv4DiscoveryScope.text(target)
                let session=LocalJBSession(configuration:.init(ip:ip,hostID:"",manual:true,limit:JBFirmware.defaultLimit,loaderPort:9021,autoDeploy:false))
                do {
                    let fd=try session.connect(9023,deadline:Date().addingTimeInterval(manualIP == nil ? 1 : 4))
                    defer{Darwin.close(fd)}
                    let hello=try session.greeting(fd,deadline:Date().addingTimeInterval(2))
                    lock.lock();matches.append(target);if let firmware=Self.reportedFirmware(hello){firmwares[ip]=firmware};lock.unlock()
                }catch {continue}
            }
        }
        return (matches.sorted().map(IPv4DiscoveryScope.text),targets.count,firmwares)
    }
    static func diagnostics(ip:String,loaderPort:UInt16)throws->[LocalJBPortResult] {
        let (local,mask)=try LANDiscovery.wifi()
        guard let peer=IPv4DiscoveryScope.parse(ip),IPv4DiscoveryScope.allowed(peer,local:local,mask:mask) else {
            throw WorkerError.invalid("Enter a private PS5 IPv4 address on the same Wi-Fi subnet.")
        }
        let session=LocalJBSession(configuration:.init(ip:ip,hostID:"",manual:true,limit:JBFirmware.defaultLimit,loaderPort:loaderPort,autoDeploy:false))
        let services:[(UInt16,String)]=[(loaderPort,"Payload listener"),(9022,"Local Oracle"),(9023,"Local worker"),(9024,"Helper shutdown")]
        return services.map { port,service in
            let started=Date()
            func result(_ passed:Bool,_ detail:String,firmware:String?=nil,version:String?=nil)->LocalJBPortResult {
                let timed=detail+" (\(Int(Date().timeIntervalSince(started)*1000)) ms)"
                TesterDiagnosticsStore.emit("TCP \(port) \(service): \(passed ? "PASS" : "NOT VERIFIED") — "+timed)
                return LocalJBPortResult(port:port,service:service,passed:passed,detail:timed,firmware:firmware,helperVersion:version)
            }
            do {
                let end=Date().addingTimeInterval(4)
                let fd=try session.connect(port,deadline:end)
                defer {Darwin.close(fd)}
                if service=="Local worker" {
                    let hello=try session.greeting(fd,deadline:end)
                    let caps=(hello["capabilities"] as? [String] ?? []).filter{$0.utf8.count<=48 && $0.utf8.allSatisfy{(48...57).contains($0)||(65...90).contains($0)||(97...122).contains($0)||$0==95||$0==45}}.prefix(12).joined(separator:", ")
                    let firmware=Self.reportedFirmware(hello),version=Self.reportedVersion(hello)
                    return result(true,"garlic-local-v1 / ps5; firmware: "+(firmware ?? "not reported")+"; helper: "+(version ?? "legacy/unknown")+"; capabilities: "+(caps.isEmpty ? "none advertised" : caps),firmware:firmware,version:version)
                }
                return result(true,"TCP reachable (service identity not verified)")
            } catch {
                return result(false,error.localizedDescription)
            }
        }
    }
    let configuration:LocalJBConfiguration
    private let lock=NSLock()
    private var ownedInstance:String?
    init(configuration:LocalJBConfiguration){self.configuration=configuration}
    private func background<T:Sendable>(_ work:@escaping @Sendable ()throws->T)async throws->T {
        let task=Task.detached(priority:.userInitiated){try work()}
        return try await withTaskCancellationHandler(operation:{try await task.value},onCancel:{task.cancel()})
    }
    private func verifyConsole()throws {
        // Direct mode uses a user-confirmed IP and firmware, not Sony discovery.
        // connect() independently enforces the private Wi-Fi subnet on every connection.
        if configuration.manual {return}
        let found=try LANDiscovery.scan(manualIP:configuration.ip,cachedIP:nil,responseWindow:6)
        guard let console=found.first,console.info.hostID.caseInsensitiveCompare(configuration.hostID) == .orderedSame,
              JBFirmware.eligible(console.info.firmware,limit:configuration.limit) else{throw WorkerError.invalid("The selected JB PS5 is offline, changed identity, or exceeds the firmware limit.")}
    }
    private func connect(_ port:UInt16,deadline:Date)throws->Int32 {
        try Task.checkCancellation()
        let (local,mask)=try LANDiscovery.wifi()
        guard let peer=IPv4DiscoveryScope.parse(configuration.ip),IPv4DiscoveryScope.allowed(peer,local:local,mask:mask) else{throw WorkerError.invalid("Connect to the same private Wi-Fi network as the JB PS5.")}
        let fd=try NativePairing.socket(false)
        do {
            var one:Int32=1
            guard setsockopt(fd,SOL_SOCKET,SO_NOSIGPIPE,&one,socklen_t(MemoryLayout<Int32>.size))==0 else{throw NativePairing.error("SO_NOSIGPIPE")}
            try NativePairing.nonblocking(fd)
            var target=NativePairing.address(peer,port:port)
            let rc=withUnsafePointer(to:&target){p in p.withMemoryRebound(to:sockaddr.self,capacity:1){Darwin.connect(fd,$0,socklen_t(MemoryLayout<sockaddr_in>.size))}}
            if rc != 0 {
                let error=errno
                if error==ECONNREFUSED{throw LocalConnectError.refused(port)}
                guard error==EINPROGRESS else{throw LocalConnectError.transport(port,error)}
                while true {
                    try Task.checkCancellation()
                    guard Date()<deadline else{throw LocalConnectError.transient(port,ETIMEDOUT)}
                    var p=pollfd(fd:fd,events:Int16(POLLOUT),revents:0)
                    let n=Darwin.poll(&p,1,100)
                    if n<0 {if errno==EINTR{continue};throw NativePairing.error("Local poll")}
                    if n==0{continue}
                    var failure:Int32=0,size=socklen_t(MemoryLayout<Int32>.size)
                    guard getsockopt(fd,SOL_SOCKET,SO_ERROR,&failure,&size)==0 else{throw NativePairing.error("Local socket status")}
                    if failure==ECONNREFUSED{throw LocalConnectError.refused(port)}
                    guard failure==0 else{throw LocalConnectError.transport(port,failure)}
                    break
                }
            }
            return fd
        }catch{Darwin.close(fd);throw error}
    }
    private func message(_ fd:Int32,deadline:Date,max:Int=65536)throws->[String:Any] {
        let header=try NativePairing.read(fd,count:4,deadline:deadline)
        let count=header.reduce(0){($0<<8)|Int($1)}
        guard (1...max).contains(count) else{throw WorkerError.invalid("Invalid local helper frame length.")}
        let data=try NativePairing.read(fd,count:count,deadline:deadline)
        guard let value=try JSONSerialization.jsonObject(with:data) as? [String:Any] else{throw WorkerError.invalid("Invalid local helper JSON.")}
        return value
    }
    private func send(_ fd:Int32,_ value:[String:Any],deadline:Date)throws {
        let data=try JSONSerialization.data(withJSONObject:value)
        guard (1...8191).contains(data.count) else{throw WorkerError.invalid("Local helper request exceeds frame limit.")}
        var size=UInt32(data.count).bigEndian
        var frame=withUnsafeBytes(of:&size){Data($0)}
        frame.append(data)
        try NativePairing.send(fd,data:frame,deadline:deadline)
    }
    private func greeting(_ fd:Int32,deadline:Date)throws->[String:Any] {
        let hello=try message(fd,deadline:deadline,max:8192)
        guard hello["type"] as? String=="hello",hello["protocol"] as? String=="garlic-local-v1",hello["platform"] as? String=="ps5" else{throw WorkerError.invalid("Incompatible local PS5 helper.")}
        return hello
    }
    private func instance(_ hello:[String:Any])->String? {
        guard let capabilities=hello["capabilities"] as? [String],capabilities.contains("shutdown"),
              hello["shutdown_port"] as? Int==9024,let id=hello["instance_id"] as? String,
              id.utf8.count==32,id.utf8.allSatisfy({(48...57).contains($0)||(97...102).contains($0)}) else{return nil}
        return id
    }
    private func deploy()throws {
        guard configuration.autoDeploy else{throw WorkerError.invalid("Start the PS5 helper manually or enable automatic deployment.")}
        let bytes=try configuration.experimental ? Self.experimentalHelperBytes() : Self.bundledHelperBytes()
        TesterDiagnosticsStore.emit("Local helper startup: bundled helper verified; connecting to configured payload listener")
        let fd=try connect(configuration.loaderPort,deadline:Date().addingTimeInterval(5))
        defer{Darwin.close(fd)}
        try NativePairing.send(fd,data:bytes,deadline:Date().addingTimeInterval(30))
        guard Darwin.shutdown(fd,SHUT_WR)==0 else{throw NativePairing.error("Finish helper delivery")}
        TesterDiagnosticsStore.emit("Local helper startup: helper bytes sent; execution is not confirmed until a compatible worker greeting arrives")
    }
    private func openWorker(deadline:Date)throws->(Int32,[String:Any]) {
        func open()throws->(Int32,[String:Any]){
            let end=min(deadline,Date().addingTimeInterval(5))
            let fd=try connect(9023,deadline:end)
            do{
                let hello=try greeting(fd,deadline:end)
                if let firmware=Self.reportedFirmware(hello),!JBFirmware.eligible(firmware,limit:configuration.limit){throw WorkerError.invalid("Worker-reported PS5 firmware exceeds the configured limit.")}
                return (fd,hello)
            }
            catch{Darwin.close(fd);throw error}
        }
        do{
            do{return try open()}
            catch LocalConnectError.transient(_,_) {
                // Retry only a fresh connection, before sending any payload.
                try Task.checkCancellation()
                Thread.sleep(forTimeInterval:0.5)
                return try open()
            }
        }
        catch LocalConnectError.refused(_) {
            try deploy()
            let until=min(deadline,Date().addingTimeInterval(45))
            while Date()<until {
                try Task.checkCancellation()
                do {
                    let pair=try open();ownedInstance=instance(pair.1);return pair
                }catch LocalConnectError.refused(_) {Thread.sleep(forTimeInterval:0.5)}
            }
            throw WorkerError.invalid("Helper was sent, but no compatible worker answered. Check the PS5 payload log.")
        }
    }
    private func synchronized<T>(_ work:()throws->T)throws->T {
        lock.lock();defer{lock.unlock()}
        try Task.checkCancellation()
        return try work()
    }
    func prepare()async throws {
        try await background{[self] in try synchronized{
            try verifyConsole()
            let (fd,_)=try openWorker(deadline:Date().addingTimeInterval(60));Darwin.close(fd)
        }}
    }
    func derive(client:Data,server:Data,deadline:Date)async throws->WorkerClient.DerivedKeys {
        try await background{[self] in try synchronized{
            guard client.count==16,server.count==16,Date()<deadline else{throw WorkerError.invalid("Invalid local Oracle handshake.")}
            try verifyConsole()
            var stage="worker greeting (9023)"
            do {
                let (worker,_)=try openWorker(deadline:deadline);Darwin.close(worker)
                stage="Oracle connection (9022)"
                let fd=try connect(9022,deadline:min(deadline,Date().addingTimeInterval(5)))
                defer{Darwin.close(fd)}
                stage="Oracle request"
                try NativePairing.send(fd,data:client+server,deadline:deadline)
                stage="Oracle response"
                let bytes=try NativePairing.read(fd,count:40,deadline:deadline)
                return WorkerClient.DerivedKeys(receiveKey:Data(bytes[0..<16]),sendKey:Data(bytes[16..<32]),receiveNonce:Data(bytes[32..<36]),sendNonce:Data(bytes[36..<40]))
            } catch is CancellationError {throw CancellationError()}
            catch {throw WorkerError.invalid("Local transfer key derivation failed at "+stage+": "+error.localizedDescription)}
        }}
    }
    func process(operation:GarlicCore.Operation,account:String,file:URL,targetTitle:String?,reuseOriginal:URL?=nil,report:@escaping @Sendable (String)->Void = {_ in})async throws->Data {
        try await background{[self] in try synchronized{
            var originalInput:LocalWorkerArchive.OriginalReuseInput?
            if let reuseOriginal {
                guard configuration.experimental,operation == .encrypt,targetTitle==nil else{throw WorkerError.invalid("Original CoW reuse requires the experimental local helper and ordinary encryption.")}
                originalInput=try LocalWorkerArchive.originalReuseInput(file:file,original:reuseOriginal)
            }
            let input=try originalInput?.archive ?? LocalWorkerArchive.input(file:file,operation:operation)
            var params=try LocalWorkerArchive.parameters(operation:operation,account:account,targetTitle:targetTitle)
            if originalInput != nil {params["reuse_original_cow"]=true}
            try verifyConsole()
            let deadline=Date().addingTimeInterval(3600)
            let (fd,hello)=try openWorker(deadline:deadline)
            defer{Darwin.close(fd)}
            if originalInput != nil,!(hello["capabilities"] as? [String] ?? []).contains("original_cow_reuse"){
                throw WorkerError.invalid("Running local helper lacks original CoW reuse. Stop the old helper and start the new experimental helper.")
            }
            if targetTitle != nil,!(hello["capabilities"] as? [String] ?? []).contains("target_title_id"){throw WorkerError.invalid("The local helper does not support target title IDs.")}
            let id=UUID().uuidString.lowercased()
            try send(fd,["type":"job","id":id,"operation":operation.rawValue,"platform":"ps5","params":params],deadline:deadline)
            var sent=false,result:Data?
            while true {
                try Task.checkCancellation()
                let value=try message(fd,deadline:deadline)
                guard value["job_id"] as? String==id else{throw WorkerError.invalid("Local worker job ID mismatch.")}
                switch value["type"] as? String {
                case "log":
                    guard let message=value["msg"] as? String else{throw WorkerError.invalid("Invalid worker log.")}
                    let level=(value["level"] as? String ?? "INFO").uppercased()
                    let safeLevel=["INFO","WARNING","ERROR","DEBUG"].contains(level) ? level : "INFO"
                    report("[\(safeLevel)] "+String(message.prefix(1000)))
                case "file_request":
                    guard !sent,result==nil else{throw WorkerError.invalid("Duplicate local input request.")}
                    sent=true
                    try send(fd,["type":"file_data","job_id":id,"size":input.count],deadline:deadline)
                    for offset in stride(from:0,to:input.count,by:65536){
                        try NativePairing.send(fd,data:input.subdata(in:offset..<min(offset+65536,input.count)),deadline:deadline)
                    }
                case "result_start":
                    guard sent,result==nil,let count=value["size"] as? Int,(5...128*1024*1024).contains(count) else{throw WorkerError.invalid("Invalid or oversized local result.")}
                    var data=Data();data.reserveCapacity(count)
                    while data.count<count {data.append(try NativePairing.read(fd,count:min(65536,count-data.count),deadline:deadline))}
                    guard data.starts(with:[80,75,3,4]) else{throw WorkerError.invalid("Local result is not a ZIP.")}
                    try originalInput?.validateResult(data)
                    result=data
                    try send(fd,["type":"result_ok","job_id":id],deadline:deadline)
                case "status":
                    switch value["status"] as? String {
                    case "running":continue
                    case "failed":throw WorkerError.invalid("Local save processing failed: "+String((value["error"] as? String ?? "Unknown worker error").prefix(250)))
                    case "done":guard let result else{throw WorkerError.invalid("Local helper completed without a result.")};return result
                    default:throw WorkerError.invalid("Unexpected local job status.")
                    }
                default:throw WorkerError.invalid("Unexpected local worker message.")
                }
            }
        }}
    }
    func stop(explicit:Bool)async throws {
        try await Task.detached(priority:.utility){[self] in
            try synchronized {
                if !explicit && ownedInstance==nil{return}
                try verifyConsole()
                let end=Date().addingTimeInterval(5)
                let fd=try connect(9023,deadline:end)
                let hello:[String:Any]
                do{hello=try greeting(fd,deadline:end);Darwin.close(fd)}
                catch{Darwin.close(fd);throw error}
                guard let id=instance(hello),explicit || id==ownedInstance else{throw WorkerError.invalid("The running helper is not the app-started instance.")}
                let control=try connect(9024,deadline:Date().addingTimeInterval(5))
                defer{Darwin.close(control)}
                let until=Date().addingTimeInterval(5)
                let reply=try message(control,deadline:until,max:8192)
                guard reply["type"] as? String=="hello",reply["protocol"] as? String=="garlic-local-control-v1",reply["instance_id"] as? String==id else{throw WorkerError.invalid("Local helper shutdown identity mismatch.")}
                try send(control,["type":"shutdown","instance_id":id],deadline:until)
                let ack=try message(control,deadline:until)
                guard ack["type"] as? String=="shutdown_accepted",ack["instance_id"] as? String==id else{throw WorkerError.invalid("Helper did not confirm shutdown.")}
                ownedInstance=nil
            }
        }.value
    }
}
