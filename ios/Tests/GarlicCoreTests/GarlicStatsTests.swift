import Foundation
import XCTest
@testable import GarlicCore

final class GarlicStatsTests:XCTestCase {
    private let response = #"{"online_now":77,"op_stats":[{"done":"441582","failed":"2467","operation":"ppr_derive","rate":"99%","total":"444107"},{"done":"195393","failed":"7692","operation":"decrypt","rate":"96%","total":"207052"},{"done":"176584","failed":"5159","operation":"encrypt","rate":"97%","total":"183835"},{"done":"106200","failed":"5422","operation":"resign","rate":"95%","total":"112531"},{"done":"1486","failed":"1379","operation":"convert","rate":"51%","total":"2865"},{"done":"1216","failed":"959","operation":"createsave","rate":"55%","total":"2230"},{"done":"0","failed":"1409","operation":"reregion","rate":"0%","total":"1443"},{"done":"1250","failed":"0","operation":"retired_notice","rate":"100%","total":"1255"},{"done":"65","failed":"176","operation":"save-swap","rate":"26%","total":"241"},{"done":"0","failed":"38","operation":"quickcodes","rate":"0%","total":"38"}],"queued":11,"stats":{"done":923776,"failed":24701,"rate":"97%","spm":62.3,"total":955597},"timestamp":1796435133,"total_users":57174,"users_per_day":1748.3,"wau":12238,"weekly_jobs":178542,"workers_online":110}"#
    func testActualAPIResponse()throws {
        let result=try GarlicStatsSnapshot.parse(Data(response.utf8))
        XCTAssertEqual(result.queued,11)
        XCTAssertEqual(result.workersOnline,110)
        XCTAssertEqual(result.onlineNow,77)
        XCTAssertEqual(result.totalUsers,57174)
        XCTAssertEqual(result.usersPerDay,1748.3)
        XCTAssertEqual(result.wau,12238)
        XCTAssertEqual(result.weeklyJobs,178542)
        XCTAssertEqual(result.stats.spm,62.3)
        XCTAssertEqual(result.stats.total,955597)
        XCTAssertEqual(result.stats.rate,"97%")
        XCTAssertEqual(result.opStats.count,10)
        XCTAssertEqual(result.opStats.first?.totalCount,444107)
        XCTAssertEqual(result.opStats.first(where:{$0.operation=="reregion"})?.failedCount,1409)
        XCTAssertEqual(result.updatedAt.timeIntervalSince1970,1796435133)
        let cached=try GarlicStatsSnapshot.parse(JSONEncoder().encode(result))
        XCTAssertEqual(cached.stats.total,result.stats.total)
    }
    func testRejectInvalidResponse()throws {
        XCTAssertThrowsError(try GarlicStatsSnapshot.parse(Data("<html>Login</html>".utf8)))
        XCTAssertThrowsError(try GarlicStatsSnapshot.parse(Data(response.replacingOccurrences(of:"\"queued\":11",with:"\"queued\":-1").utf8)))
        XCTAssertThrowsError(try GarlicStatsSnapshot.parse(Data(response.replacingOccurrences(of:"\"done\":\"441582\"",with:"\"done\":\"bad\"").utf8)))
    }
}
