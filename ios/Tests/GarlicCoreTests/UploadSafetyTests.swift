import XCTest
@testable import GarlicCore

final class UploadSafetyTests:XCTestCase {
    func testIdleWatch(){
        var watch=UploadIdleWatch()
        XCTAssertEqual(watch.check(at:1000),.none)
        watch.activity(at:0)
        XCTAssertEqual(watch.check(at:59),.none)
        XCTAssertEqual(watch.check(at:60),.warn)
        XCTAssertEqual(watch.check(at:61),.none)
        watch.beginKeys()
        XCTAssertEqual(watch.check(at:1000),.none)
        watch.endKeys(at:1000)
        XCTAssertEqual(watch.check(at:1060),.warn)
        XCTAssertEqual(watch.check(at:1360),.stop)
        watch.beginPayload()
        XCTAssertEqual(watch.check(at:2000),.none)
    }
    func testPrivacy(){
        let text=PrivacyText.redact("Uploading PPSA12345 for Demo User at 192.168.0.20, user@example.com, 0123456789abcdef",names:["Demo User"])
        XCTAssertTrue(text.contains("Uploading PPSA12345"))
        XCTAssertFalse(text.contains("Demo User"))
        XCTAssertFalse(text.contains("192.168"))
        XCTAssertFalse(text.contains("example.com"))
        XCTAssertFalse(text.contains("0123456789abcdef"))
    }
}
