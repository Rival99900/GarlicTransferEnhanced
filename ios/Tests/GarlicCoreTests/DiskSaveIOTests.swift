import Foundation
import XCTest
@testable import GarlicCore

final class DiskSaveIOTests:XCTestCase {
    private func withFolder(_ body:(URL)throws->Void)throws {
        let root=FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at:root,withIntermediateDirectories:false)
        defer{try? FileManager.default.removeItem(at:root)}
        try body(root)
    }
    func testStoredArchiveRoundTripAndLimit()throws {
        try withFolder {root in
            let input=root.appendingPathComponent("input")
            let data=Data(repeating:0xAB,count:DiskSaveIO.blockSize*3+7)
            try data.write(to:input)
            let zip=root.appendingPathComponent("archive.zip")
            let files=[(name:"folder/data.bin",url:input)]
            try DiskSaveIO.storedZIP(files,to:zip,limit:2*1024*1024)
            let old=try SaveOwner.storedZIP([.init(name:"folder/data.bin",bytes:data)],limit:2*1024*1024)
            XCTAssertEqual(try Data(contentsOf:zip),old)
            let output=root.appendingPathComponent("output")
            try FileManager.default.createDirectory(at:output,withIntermediateDirectories:false)
            try SaveOwner.extractArchive(at:zip,to:output)
            XCTAssertEqual(try Data(contentsOf:output.appendingPathComponent("folder/data.bin")),data)
            let tooSmall=root.appendingPathComponent("too-small.zip")
            XCTAssertThrowsError(try DiskSaveIO.storedZIP(files,to:tooSmall,limit:data.count))
            XCTAssertFalse(FileManager.default.fileExists(atPath:tooSmall.path))
        }
    }
    func testDeflatedExtractionAndCRC()throws {
        try withFolder {root in
            let fixture="UEsDBBQAAAAIAGMQhV2AdAl1IgAAAHAXAAAIAAAAZGF0YS5iaW7txKEJAAAIALBbxSCCyf+DR1i3sIqdzrJt27Zt27Zt248PUEsBAhQDFAAAAAgAYxCFXYB0CXUiAAAAcBcAAAgAAAAAAAAAAAAAAIABAAAAAGRhdGEuYmluUEsFBgAAAAABAAEANgAAAEgAAAAAAA=="
            let zip=root.appendingPathComponent("deflated.zip")
            let bytes=try XCTUnwrap(Data(base64Encoded:fixture))
            try bytes.write(to:zip)
            let output=root.appendingPathComponent("output")
            try FileManager.default.createDirectory(at:output,withIntermediateDirectories:false)
            try SaveOwner.extractArchive(at:zip,to:output)
            XCTAssertEqual(try Data(contentsOf:output.appendingPathComponent("data.bin")),Data(String(repeating:"garlic",count:1000).utf8))
            var corrupted=bytes;corrupted[72+16] ^= 1
            try corrupted.write(to:zip)
            let bad=root.appendingPathComponent("bad")
            try FileManager.default.createDirectory(at:bad,withIntermediateDirectories:false)
            XCTAssertThrowsError(try SaveOwner.extractArchive(at:zip,to:bad))
            XCTAssertFalse(FileManager.default.fileExists(atPath:bad.appendingPathComponent("data.bin").path))
        }
    }
    func testMultipartFileMatchesExistingBody()throws {
        try withFolder {root in
            let input=root.appendingPathComponent("save.bin"),output=root.appendingPathComponent("body")
            let bytes=Data(repeating:0x41,count:DiskSaveIO.blockSize+5)
            try bytes.write(to:input)
            try WorkerClient.writeMultipart(operation:.resign,account:"0123456789abcdef",file:input,size:bytes.count,boundary:"TEST",to:output)
            XCTAssertEqual(try Data(contentsOf:output),try WorkerClient.multipart(operation:.resign,account:"0123456789abcdef",filename:"save.bin",input:bytes,boundary:"TEST"))
        }
    }
}
