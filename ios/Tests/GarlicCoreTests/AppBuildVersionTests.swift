import XCTest
@testable import GarlicCore

final class AppBuildVersionTests:XCTestCase {
    func testNumericVersionAndBuildOrder()throws {
        let old=try XCTUnwrap(AppBuildVersion(version:"0.4.9",build:20))
        let newer=try XCTUnwrap(AppBuildVersion(version:"0.4.10",build:21))
        XCTAssertLessThan(old,newer)
        XCTAssertLessThan(newer,try XCTUnwrap(AppBuildVersion(version:"0.4.10",build:22)))
    }
    func testVersionOnlyIPAName()throws {
        let parsed=try XCTUnwrap(AppBuildVersion(ipaFilename:"GarlicTransfer-iOS-0.4.97.ipa",build:108))
        XCTAssertEqual(parsed.ipaFilename,"GarlicTransfer-iOS-0.4.97.ipa")
        XCTAssertNil(AppBuildVersion(ipaFilename:"GarlicTransfer-iOS-00.4.97.ipa",build:108))
        XCTAssertNil(AppBuildVersion(ipaFilename:"GarlicTransfer-iOS-0.4.97.ipa.sha256",build:108))
        XCTAssertNil(AppBuildVersion(ipaFilename:"GarlicTransfer-iOS-0.4.97.ipa",build:0))
    }
    func testArtifactNames() {
        XCTAssertEqual(AppBuildVersion(artifact:"GarlicTransfer-iOS-prototype-unsigned-v0.4.26-b37"),AppBuildVersion(version:"0.4.26",build:37))
        XCTAssertNil(AppBuildVersion(artifact:"GarlicTransfer-iOS-prototype-unsigned"))
        XCTAssertNil(AppBuildVersion(artifact:"GarlicTransfer-iOS-prototype-unsigned-v0.4.x-b37"))
        XCTAssertNil(AppBuildVersion(version:"0.4",build:37))
        XCTAssertNil(AppBuildVersion(version:"0.4.26",build:0))
    }
}
