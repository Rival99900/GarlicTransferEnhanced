import XCTest
@testable import GarlicCore

final class TransferStageTests:XCTestCase {
    func testADownloadFollowsItsPhases() {
        XCTAssertEqual(TransferStage.download(phase:"connecting",message:"Verifying paired console…"),TransferStage(step:0,mood:.active))
        XCTAssertEqual(TransferStage.download(phase:"connecting",message:"Press the PS5 power button briefly until it beeps, then release. Keep the app open."),TransferStage(step:0,mood:.attention))
        XCTAssertEqual(TransferStage.download(phase:"connecting",message:"Reading PS5 save catalogue…").step,1)
        XCTAssertEqual(TransferStage.download(phase:"select",message:""),TransferStage(step:1,mood:.attention))
        XCTAssertEqual(TransferStage.download(phase:"receiving",message:"Downloading Room of 3 Doors: 3.0 of 12.0 MiB · 5.0 MiB/s · ETA 0:02"),TransferStage(step:2,mood:.active,share:0.25))
        XCTAssertNil(TransferStage.download(phase:"receiving",message:"Opening the save").share)
        XCTAssertEqual(TransferStage.download(phase:"finish",message:"").mood,.done)
    }

    func testAnUploadFollowsItsLog() {
        var log=["--- New upload attempt: 1 selected results ---","Transfer complete — 1/1 save images sent","--- New upload attempt: 1 selected results ---","Preparing and validating selected saves…"]
        XCTAssertEqual(TransferStage.upload(log),TransferStage(step:0,mood:.active))
        log.append("[Preflight] Prepared payload integrity verified. Original catalogue entry preserved.")
        XCTAssertEqual(TransferStage.upload(log),TransferStage(step:1,mood:.attention))
        log.append("[Data] Sending file record — a, 5 bytes, checksum verified.")
        XCTAssertEqual(TransferStage.upload(log),TransferStage(step:2,mood:.active))
        log.append("Sent 6 of 12 MiB — a")
        XCTAssertEqual(TransferStage.upload(log).share,0.5)
        log.append("All prepared images and original end-of-files record sent. Waiting for console transfer completion.")
        XCTAssertEqual(TransferStage.upload(log),TransferStage(step:3,mood:.active))
        log.append("Transfer complete — 1/1 save images sent and PS5 end-session acknowledged.")
        XCTAssertEqual(TransferStage.upload(log).mood,.done)
        XCTAssertEqual(TransferStage.upload([],needsPower:true),TransferStage(step:1,mood:.attention))
    }
}
