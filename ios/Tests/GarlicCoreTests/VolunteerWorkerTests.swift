import Foundation
import XCTest
@testable import GarlicCore

final class VolunteerWorkerTests:XCTestCase {
    func testOfficialPayloadStatus()throws {
        func release(_ tag:String,_ digest:String?,size:Int=VolunteerWorkerRelease.size)throws->Data {
            var asset:[String:Any]=["name":"garlic-worker-ps5.elf","size":size]
            if let digest {asset["digest"]=digest}
            return try JSONSerialization.data(withJSONObject:["tag_name":tag,"assets":[asset]])
        }
        let digest="sha256:"+VolunteerWorkerRelease.sha256
        XCTAssertEqual(VolunteerWorkerRelease.status(latestReleaseJSON:try release(VolunteerWorkerRelease.version,digest)),.current)
        XCTAssertEqual(VolunteerWorkerRelease.status(latestReleaseJSON:try release("v9.9.9",digest)),.different)
        XCTAssertEqual(VolunteerWorkerRelease.status(latestReleaseJSON:try release(VolunteerWorkerRelease.version,digest,size:1)),.different)
        XCTAssertEqual(VolunteerWorkerRelease.status(latestReleaseJSON:try release(VolunteerWorkerRelease.version,nil)),.unknown)
        XCTAssertEqual(VolunteerWorkerRelease.status(latestReleaseJSON:Data()),.unknown)
    }
    func testPinnedPayloadIdentity() {
        XCTAssertTrue(VolunteerWorkerRelease.matchesPayload(size:231144,digest:VolunteerWorkerRelease.sha256,hasELFMagic:true))
        XCTAssertFalse(VolunteerWorkerRelease.matchesPayload(size:231143,digest:VolunteerWorkerRelease.sha256,hasELFMagic:true))
        XCTAssertFalse(VolunteerWorkerRelease.matchesPayload(size:231144,digest:"bad",hasELFMagic:true))
        XCTAssertFalse(VolunteerWorkerRelease.matchesPayload(size:231144,digest:VolunteerWorkerRelease.sha256,hasELFMagic:false))
        XCTAssertEqual(VolunteerWorkerRelease.url.host,"github.com")
        XCTAssertEqual(VolunteerWorkerRelease.loaderPort,9021)
        XCTAssertEqual(VolunteerWorkerRelease.killPort,8088)
    }
    func testVolunteerConfigurationDefaultsAndBounds() {
        let config=VolunteerWorkerConfig()
        XCTAssertEqual(config.settingsText,"serverHost=garlicsaves.com\nserverPort=80\nconnectionMode=http\npollInterval=60\nhttpConcurrentWorkers=1\nkillPort=8088\n")
        let bounded=VolunteerWorkerConfig(pollInterval:0,httpWorkers:99)
        XCTAssertEqual(bounded.pollInterval,30)
        XCTAssertEqual(bounded.httpWorkers,8)
        XCTAssertEqual(VolunteerWorkerConfig(pollInterval:999,httpWorkers:0).pollInterval,600)
        XCTAssertEqual(VolunteerWorkerConfig(pollInterval:999,httpWorkers:0).httpWorkers,1)
        XCTAssertFalse(config.settingsText.contains("workerKey"))
    }
    func testExistingConfigurationMergePreservesWorkerKeyAndOtherSettings()throws {
        let original=Data("workerKey=example-test-key\n# keep\nconcurrentWorkers=3\nhttpConcurrentWorkers=1\npollInterval=60\nworkDir=/data/garlic/work\n".utf8)
        XCTAssertEqual(try VolunteerWorkerConfig.existingSettings(original),VolunteerWorkerConfig())
        let reversed=Data("workerKey=example-test-key\nhttpConcurrentWorkers=1\nconcurrentWorkers=3\n".utf8)
        XCTAssertEqual(try VolunteerWorkerConfig.existingSettings(reversed).httpWorkers,3)
        let updated=VolunteerWorkerConfig(pollInterval:120,httpWorkers:2)
        let merged=try updated.mergedExisting(original)
        XCTAssertEqual(try VolunteerWorkerConfig.existingSettings(merged),updated)
        let text=String(decoding:merged,as:UTF8.self)
        XCTAssertTrue(text.contains("workerKey=example-test-key"))
        XCTAssertTrue(text.contains("workDir=/data/garlic/work"))
        XCTAssertTrue(text.contains("# keep"))
        XCTAssertThrowsError(try updated.mergedExisting(Data("workerKey=x\nkillPort=9999\n".utf8)))
        XCTAssertThrowsError(try updated.mergedExisting(Data("pollInterval=60\n".utf8)))
        XCTAssertThrowsError(try updated.mergedExisting(Data("workerKey=x\nworkerKey=y\n".utf8)))
    }
    func testEditableVolunteerSettings()throws {
        let original=VolunteerWorkerConfig(pollInterval:60,httpWorkers:1)
        XCTAssertEqual(try VolunteerWorkerConfig.editedSettings(original.settingsText),original)
        let edited=original.settingsText.replacingOccurrences(of:"pollInterval=60",with:"pollInterval=45").replacingOccurrences(of:"httpConcurrentWorkers=1",with:"httpConcurrentWorkers=2")
        XCTAssertEqual(try VolunteerWorkerConfig.editedSettings(edited),VolunteerWorkerConfig(pollInterval:45,httpWorkers:2))
        for invalid in [edited+"workerKey=example-key\n",edited+"workDir=/other\n",edited+"pollInterval=90\n",edited.replacingOccurrences(of:"pollInterval=45",with:"pollInterval=0"),edited.replacingOccurrences(of:"killPort=8088",with:"killPort=9999"),edited.replacingOccurrences(of:"serverHost=garlicsaves.com",with:"serverHost=other"),edited.replacingOccurrences(of:"httpConcurrentWorkers=2",with:"httpConcurrentWorkers=9")] {
            XCTAssertThrowsError(try VolunteerWorkerConfig.editedSettings(invalid))
        }
    }
    func testOfficialWebsiteConfiguration()throws {
        let official=Data("serverHost=garlicsaves.com\nserverPort=80\nworkerKey=example-volunteer-key\npollInterval=30\n".utf8)
        let parsed=try VolunteerWorkerConfig.existingSettings(official)
        XCTAssertEqual(parsed.pollInterval,30)
        XCTAssertEqual(parsed.httpWorkers,1)
        XCTAssertEqual(try VolunteerWorkerConfig.existingSettings(parsed.mergedExisting(official)),parsed)
    }
    func testFirstTimeVolunteerConfiguration()throws {
        let config=VolunteerWorkerConfig(pollInterval:120,httpWorkers:1)
        let fresh=try config.newConfiguration(workerKey:"example-volunteer-key")
        XCTAssertEqual(try VolunteerWorkerConfig.existingSettings(fresh),config)
        XCTAssertTrue(String(decoding:fresh,as:UTF8.self).contains("workerKey=example-volunteer-key"))
        let defaultConfig=Data("serverHost=garlicsaves.com\nworkerKey=changeme\n# preserve\n".utf8)
        let merged=try config.mergedExisting(defaultConfig,workerKey:"example-volunteer-key")
        XCTAssertEqual(try VolunteerWorkerConfig.existingSettings(merged),config)
        XCTAssertTrue(String(decoding:merged,as:UTF8.self).contains("# preserve"))
        XCTAssertFalse(String(decoding:merged,as:UTF8.self).contains("changeme"))
        XCTAssertThrowsError(try config.newConfiguration(workerKey:"a\nserverHost=other"))
        XCTAssertThrowsError(try config.newConfiguration(workerKey:"changeme"))
        XCTAssertThrowsError(try config.mergedExisting(Data("serverHost=other\n".utf8),workerKey:"example"))
    }
    func testVolunteerStopRequestPersistsAndOlderReceiptsDecode()throws {
        let old=Data(#"{"ip":"192.168.1.10","hostID":"abcdef","delivered":true}"#.utf8)
        var receipt=try JSONDecoder().decode(VolunteerWorkerReceipt.self,from:old)
        XCTAssertNil(receipt.stopRequested)
        XCTAssertTrue(receipt.delivered)
        receipt.stopRequested=true
        let restored=try JSONDecoder().decode(VolunteerWorkerReceipt.self,from:JSONEncoder().encode(receipt))
        XCTAssertEqual(restored,receipt)
        XCTAssertEqual(restored.stopRequested,true)
        XCTAssertTrue(restored.allowsEmergencyStop(ip:"192.168.1.10",hostID:"abcdef"))
    }
    func testReceiptPreventsCrossConsoleStop()throws {
        var receipt=VolunteerWorkerReceipt(ip:"192.168.1.10",hostID:"ABCDEF")
        XCTAssertTrue(receipt.conflicts(ip:"192.168.1.10",hostID:"other"))
        XCTAssertTrue(receipt.conflicts(ip:"192.168.1.12",hostID:"abcdef"))
        XCTAssertFalse(receipt.conflicts(ip:"192.168.1.12",hostID:"other"))
        XCTAssertFalse(receipt.allowsEmergencyStop(ip:"192.168.1.10",hostID:"abcdef"))
        receipt.delivered=true
        XCTAssertTrue(receipt.allowsEmergencyStop(ip:"192.168.1.10",hostID:"ABCDEF"))
        XCTAssertFalse(receipt.allowsEmergencyStop(ip:"192.168.1.12",hostID:"abcdef"))
        XCTAssertFalse(receipt.allowsEmergencyStop(ip:"192.168.1.10",hostID:"other"))
        XCTAssertEqual(try JSONDecoder().decode(VolunteerWorkerReceipt.self,from:JSONEncoder().encode(receipt)),receipt)
    }
}
