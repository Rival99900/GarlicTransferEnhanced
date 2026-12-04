import XCTest
@testable import GarlicCore

final class AppUpdateErrorTests:XCTestCase {
    func testRateLimitAndPermissionErrors() {
        func message(_ code:Int,_ remaining:String?=nil,_ retry:String?=nil,_ secondary:Bool=false)->String {
            AppUpdateCheck.failureMessage(status:code,stage:"workflow runs",rateRemaining:remaining,retryAfter:retry,secondaryLimit:secondary)
        }
        XCTAssertTrue(message(403,"0").contains("rate limit"))
        XCTAssertTrue(message(403,"12","30").contains("rate limit"))
        XCTAssertTrue(message(403,nil,nil,true).contains("rate limit"))
        XCTAssertTrue(message(429).contains("rate limit"))
        XCTAssertTrue(message(403,"12").contains("Actions read-only"))
        XCTAssertTrue(message(404).contains("HTTP 404"))
        XCTAssertTrue(message(401).contains("expired"))
    }
}
