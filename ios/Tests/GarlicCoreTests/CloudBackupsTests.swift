import Foundation
import XCTest
@testable import GarlicCore

final class CloudBackupsTests:XCTestCase {
    private let account="0807060504030201"
    private let id=String(repeating:"0",count:32)
    private var root:URL!

    override func setUpWithError()throws {
        root=FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString,isDirectory:true)
        try FileManager.default.createDirectory(at:root,withIntermediateDirectories:true)
    }
    override func tearDown() {try? FileManager.default.removeItem(at:root)}

    private func folder(_ name:String)throws->URL {
        let url=root.appendingPathComponent(name,isDirectory:true)
        try FileManager.default.createDirectory(at:url,withIntermediateDirectories:true)
        return url
    }
    func testABackupComesBackForItsAccountOnly()throws {
        let saves=try ["sdimg_first","sdimg_second"].map {name->(name:String,url:URL) in
            let url=root.appendingPathComponent(UUID().uuidString)
            try Data(name.utf8).write(to:url)
            return (name,url)
        }
        let bundle=root.appendingPathComponent("one.gsbackup")
        try CloudBundle.pack(account:account,title:"PPSA12345",files:saves,to:bundle)
        let found=try CloudBundle.unpack(bundle,accounts:["1111111111111111",account],title:"PPSA12345",into:folder("out"))
        XCTAssertEqual(found.account,account)
        XCTAssertEqual(found.files.map(\.lastPathComponent),saves.map(\.name))
        XCTAssertEqual(try found.files.map{try Data(contentsOf:$0)},saves.map{Data($0.name.utf8)})
        XCTAssertThrowsError(try CloudBundle.unpack(bundle,accounts:["1111111111111111"],title:"PPSA12345",into:folder("a")))
        XCTAssertThrowsError(try CloudBundle.unpack(bundle,accounts:[account],title:"PPSA00000",into:folder("b")))
        var bytes=try Data(contentsOf:bundle)
        bytes[bytes.count-40] ^= 1
        try bytes.write(to:bundle)
        let damaged=try folder("c")
        XCTAssertThrowsError(try CloudBundle.unpack(bundle,accounts:[account],title:"PPSA12345",into:damaged))
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath:damaged.path),[])
    }
    /// SHA-256 of "0102030405060708": the account as the console and the desktop app write it.
    func testTheAccountIsTheOneOfTheDesktopApp() {
        XCTAssertEqual(CloudBundle.owner(ofWorkerAccount:account),"44b89446afe2a5bc40d74a2197be17081004f8f95d81b8446652614cd53290c5")
        XCTAssertNil(CloudBundle.owner(ofWorkerAccount:"short"))
    }
    func testNamesAndAddressesThatLeaveTheirPlaceAreRefused()throws {
        for name in ["../escape","a/b",".hidden","a\\b","","end."] {XCTAssertFalse(CloudBundle.safeName(name),name)}
        XCTAssertTrue(CloudBundle.safeName("sdimg_SAVEDATA0"))
        XCTAssertNoThrow(try CloudClient.storageURL("https://garlicsaves-backups.us-iad-18.linodeobjects.com/pilot/\(id)?partNumber=1",id:id))
        for address in ["http://garlicsaves-backups.linodeobjects.com/pilot/\(id)","https://garlicsaves-backups.linodeobjects.com.example.org/pilot/\(id)",
                        "https://garlicsaves-backups.linodeobjects.com:8443/pilot/\(id)","https://example.org/\(id)","https://garlicsaves-backups.linodeobjects.com/pilot/other"] {
            XCTAssertThrowsError(try CloudClient.storageURL(address,id:id),address)
        }
        XCTAssertNil(CloudClient(origin:URL(string:"https://example.org")!,credentials:Credentials(worker_key:"key",installation_id:"one",username:nil)))
    }
    func testTheAnswerOfGarlicSavesIsRead()throws {
        let text="{\"write\":true,\"backups\":[{\"id\":\"\(id)\",\"name\":\"Astro Bot - PPSA21567.gsbackup\",\"title_id\":\"PPSA21567\",\"size_bytes\":2048,\"state\":\"ready\"},{\"id\":\"\(String(repeating:"1",count:32))\",\"name\":\"photo.zip\",\"size_bytes\":1024,\"state\":\"uploading\"},{\"id\":\"nothing\"}]}"
        let answer=try XCTUnwrap(JSONSerialization.jsonObject(with:Data(text.utf8)) as? [String:Any])
        guard case .ready(let member,let used,let backups)=CloudClient.read(answer) else{return XCTFail("no answer")}
        XCTAssertTrue(member)
        XCTAssertEqual(used,3072)
        XCTAssertEqual(backups.map(\.restorable),[true,false])
        XCTAssertEqual(backups.map(\.ready),[true,false])
    }
    func testABackupCarriesTheNameOfItsGame() {
        XCTAssertEqual(CloudBundle.backupName(title:"PPSA21567",game:"Astro: Bot"),"Astro Bot - PPSA21567.gsbackup")
        XCTAssertEqual(CloudBundle.backupName(title:"PPSA00000",game:nil),"PPSA00000.gsbackup")
    }
}
