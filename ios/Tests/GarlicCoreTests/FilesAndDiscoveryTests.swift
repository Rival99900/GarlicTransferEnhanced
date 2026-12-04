import XCTest
@testable import GarlicCore

final class FilesAndDiscoveryTests:XCTestCase {
    func testLargerHomeNetwork()throws {
        let local=try XCTUnwrap(IPv4DiscoveryScope.parse("192.168.5.10"))
        let peer=try XCTUnwrap(IPv4DiscoveryScope.parse("192.168.4.191"))
        let targets=IPv4DiscoveryScope.expandedTargets(local:local,mask:0xfffffc00)
        XCTAssertTrue(targets.contains(peer))
        XCTAssertEqual(targets.count,1021)
        XCTAssertEqual(Set(targets).count,targets.count)
        XCTAssertTrue(targets.allSatisfy{IPv4DiscoveryScope.allowed($0,local:local,mask:0xfffffc00)})
        XCTAssertEqual(IPv4DiscoveryScope.expandedTargets(local:local,mask:0xfffffc00,preferred:peer).first,peer)
        XCTAssertLessThanOrEqual(IPv4DiscoveryScope.expandedTargets(local:local,mask:0xffff0000).count,1022)
    }
    func testResultArchiveFiles()throws {
        let input=[SaveOwner.HandoffEntry(name:"sce_sys/param.sfo",bytes:Data([1,2,3])),
            .init(name:"save.dat",bytes:Data([4,5,6]))]
        let archive=try SaveOwner.storedZIP(input,limit:65536)
        var output:[String:Data]=[:]
        try SaveOwner.visitArchiveFiles(archive){name,bytes in output[name]=bytes}
        XCTAssertEqual(output["sce_sys/param.sfo"],Data([1,2,3]))
        XCTAssertEqual(output["save.dat"],Data([4,5,6]))
        XCTAssertEqual(output.count,2)
    }
}
