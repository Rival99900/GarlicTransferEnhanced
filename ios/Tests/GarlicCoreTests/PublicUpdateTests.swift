import Foundation
import XCTest
@testable import GarlicCore

final class PublicUpdateTests:XCTestCase {
    func testEditableChangelogFiltersAndBounds() {
        let notes=ActionsUpdateCheck.editableChangelog(["Fix save grouping\nDetails","ci: update cache","Docs: notes","Merge branch","Build package","Trigger candidate build","Keep me [skip ci]","Added support"])
        XCTAssertEqual(notes,"- Fix save grouping\n- Added support")
        XCTAssertEqual(ActionsUpdateCheck.editableChangelog(["ci: only"]),"- Maintenance and stability improvements.")
        let long=ActionsUpdateCheck.editableChangelog([String(repeating:"😀",count:1500)])
        XCTAssertLessThanOrEqual(long.utf8.count,4000)
        XCTAssertFalse(ActionsUpdateCheck.editableChangelog(["Fix <!-- hidden -->"]).contains("<!--"))
    }
    func testChangelogSourceSelection()throws {
        let old=String(repeating:"a",count:40),current=String(repeating:"b",count:40)
        let rows:[[String:Any]]=[
            ["tag_name":"v0.4.22","draft":false,"prerelease":false,"published_at":"2026-11-30T10:00:00Z","body":"<!-- garlic-source:\(old) -->"],
            ["tag_name":"v0.4.23","draft":false,"prerelease":false,"published_at":"2026-12-01T10:00:00Z","body":"<!-- garlic-source:\(current) -->"],
            ["tag_name":"v0.4.24","draft":true,"prerelease":false,"published_at":"2026-12-02T10:00:00Z","body":"<!-- garlic-source:\(old) -->"]
        ]
        let data=try JSONSerialization.data(withJSONObject:rows)
        XCTAssertEqual(try ActionsUpdateCheck.changelogSourceSHA(data,version:"0.4.22",type:.stable),old)
        XCTAssertEqual(try ActionsUpdateCheck.changelogSourceSHA(data,version:"0.4.25",type:.stable),current)
        XCTAssertEqual(try ActionsUpdateCheck.changelogSourceSHA(data,version:"0.4.23",type:.prerelease),current)
        XCTAssertNil(try ActionsUpdateCheck.changelogSourceSHA(Data("[]".utf8),version:"0.4.23",type:.stable))
    }
    func testDeveloperIdentityAuthorization()throws {
        XCTAssertTrue(ActionsUpdateCheck.developerIdentityAllowed(login:"JXZ4Y",repositoryMetadata:nil))
        XCTAssertFalse(ActionsUpdateCheck.developerIdentityAllowed(login:"random-user",repositoryMetadata:nil))
        XCTAssertFalse(ActionsUpdateCheck.developerIdentityAllowed(login:"",repositoryMetadata:nil))
        func metadata(_ permissions:[String:Bool],repo:String="jxz4y/GarlicTransfer-iOS")throws->Data {
            try JSONSerialization.data(withJSONObject:["full_name":repo,"permissions":permissions])
        }
        for role in ["push","maintain","admin"] {
            XCTAssertTrue(ActionsUpdateCheck.developerIdentityAllowed(login:"collaborator",repositoryMetadata:try metadata([role:true])))
        }
        XCTAssertFalse(ActionsUpdateCheck.developerIdentityAllowed(login:"reader",repositoryMetadata:try metadata(["pull":true,"push":false])))
        XCTAssertFalse(ActionsUpdateCheck.developerIdentityAllowed(login:"collaborator",repositoryMetadata:try metadata(["push":true],repo:"someone/other")))
        XCTAssertFalse(ActionsUpdateCheck.developerIdentityAllowed(login:"random-user",repositoryMetadata:Data("{}".utf8)))
    }
    func testPublicReleaseSelection()throws {
        let digest="sha256:"+String(repeating:"a",count:64)
        func release(_ build:Int,_ run:Int,_ draft:Bool=false,_ hash:String?=nil)->[String:Any] {
            ["tag_name":"ios-build-\(run)","draft":draft,"assets":[["id":run,"name":"GarlicTransfer-iOS-prototype-unsigned-v0.4.94-b\(build).ipa","state":"uploaded","digest":hash ?? digest,"size":1024]]]
        }
        let data=try JSONSerialization.data(withJSONObject:[release(104,1),release(105,2),release(106,3,true),release(107,4,false,"invalid")])
        let result=try XCTUnwrap(AppUpdateCheck.latestPublicBuild(data))
        XCTAssertEqual(result.version.build,105)
        XCTAssertEqual(result.runID,2)
        XCTAssertEqual(result.downloadURL.host,"github.com")
        XCTAssertEqual(result.digest,digest)
        XCTAssertNil(try AppUpdateCheck.latestPublicBuild(JSONSerialization.data(withJSONObject:[release(104,1)])))
    }
    func testVersionOnlyIPAWithBuildInTag()throws {
        let digest="sha256:"+String(repeating:"b",count:64)
        func release(_ tag:String,_ name:String)->[String:Any] {
            ["tag_name":tag,"draft":false,"assets":[["id":1,"name":name,"state":"uploaded","digest":digest,"size":1024]]]
        }
        let data=try JSONSerialization.data(withJSONObject:[
            release("ios-build-1","GarlicTransfer-iOS-prototype-unsigned-v0.4.96-b107.ipa"),
            release("ios-build-2-b108","GarlicTransfer-iOS-0.4.97.ipa"),
            release("ios-build-3-b109","GarlicTransfer-iOS-0.4.97.ipa"),
            release("ios-build-4","GarlicTransfer-iOS-9.9.9.ipa"),
            release("ios-build-5-b110","GarlicTransfer-iOS-09.9.9.ipa"),
            release("ios-build-6-b0109","GarlicTransfer-iOS-9.9.9.ipa"),
            release("ios-build-7-b110","GarlicTransfer-iOS-9.9.9.ipa.sha256")
        ])
        let result=try XCTUnwrap(AppUpdateCheck.latestPublicBuild(data))
        XCTAssertEqual(result.version,AppBuildVersion(version:"0.4.97",build:109))
        XCTAssertEqual(result.assetName,"GarlicTransfer-iOS-0.4.97.ipa")
        XCTAssertEqual(result.tag,"ios-build-3-b109")
        XCTAssertEqual(result.downloadURL.path,"/jxz4y/GarlicTransfer-iOS/releases/download/ios-build-3-b109/GarlicTransfer-iOS-0.4.97.ipa")
    }
    func testInstalledReleaseStatus()throws {
        let digest="sha256:"+String(repeating:"a",count:64)
        func release(_ name:String,_ pre:Bool,_ run:Int)->[String:Any] {
            ["tag_name":"ios-build-\(run)-b109","name":name,"draft":false,"prerelease":pre,"assets":[["id":run,"name":"GarlicTransfer-iOS-0.4.98.ipa","state":"uploaded","digest":digest,"size":1024]]]
        }
        func parse(_ releases:[[String:Any]])throws->AvailableAppBuild {
            try XCTUnwrap(AppUpdateCheck.latestPublicBuild(JSONSerialization.data(withJSONObject:releases)))
        }
        let alpha=try parse([release("Alpha build",false,1)])
        let beta=try parse([release("Beta build",false,2)])
        let flagged=try parse([release("Development build",true,3)])
        let stable=try parse([release("Stable",false,4)])
        let old=AppBuildVersion(version:"0.4.97",build:108)
        let next=AppBuildVersion(version:"0.4.99",build:110)
        XCTAssertTrue(alpha.isPrerelease)
        XCTAssertTrue(beta.isPrerelease)
        XCTAssertTrue(flagged.isPrerelease)
        XCTAssertFalse(stable.isPrerelease)
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:old,latest:alpha),.outdated)
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:alpha.version,latest:alpha),.prerelease)
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:stable.version,latest:stable),.current)
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:next,latest:stable),.newerUnpublished)
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:old,latest:nil),.unknown)
        XCTAssertFalse(try parse([release("Stable",false,4),release("Beta",true,5)]).isPrerelease)
    }

    func testCleanVersionTagsAndLegacyCompatibility()throws {
        let digest="sha256:"+String(repeating:"a",count:64)
        func release(_ tag:String,_ version:String,_ build:Int,_ run:Int,_ pre:Bool=false,_ draft:Bool=false,_ label:String?=nil)->[String:Any] {
            let name="GarlicTransfer-iOS-\(version).ipa"
            return ["tag_name":tag,"name":"Edited release title","draft":draft,"prerelease":pre,"assets":[
                ["id":run,"name":name,"state":"uploaded","digest":digest,"size":1024],
                ["id":run+1000,"name":name+".sha256","state":"uploaded","size":96,"label":label ?? "SHA-256 checksum (build \(build), run \(run))"]
            ]]
        }
        func parse(_ values:[[String:Any]])throws->AvailableAppBuild? {
            try AppUpdateCheck.latestPublicBuild(JSONSerialization.data(withJSONObject:values))
        }
        let legacy=release("ios-build-50-b111","0.4.100",111,50,true)
        let beta=release("v0.4.23-beta.1","0.4.23",120,60,true)
        let stable=release("v0.4.23","0.4.23",121,61)
        XCTAssertEqual(try parse([legacy])?.version.build,111)
        XCTAssertEqual(try parse([legacy,beta])?.tag,"v0.4.23-beta.1")
        XCTAssertTrue(try XCTUnwrap(parse([beta])).isPrerelease)
        XCTAssertEqual(try parse([beta,stable,legacy])?.version.build,121)
        XCTAssertEqual(try parse([stable])?.runID,61)
        XCTAssertEqual(try parse([stable])?.downloadURL.path,"/jxz4y/GarlicTransfer-iOS/releases/download/v0.4.23/GarlicTransfer-iOS-0.4.23.ipa")
        XCTAssertFalse(try XCTUnwrap(parse([stable])).isPrerelease)
        XCTAssertEqual(try parse([legacy,stable])?.tag,"v0.4.23")
        XCTAssertEqual(try parse([stable,legacy])?.tag,"v0.4.23")
        let later=release("v0.4.24","0.4.24",123,70)
        XCTAssertEqual(try parse([legacy,later,stable])?.tag,"v0.4.24")
        let invalid=release("v0.4.24","0.4.24",123,70,false,false,"bad")
        XCTAssertEqual(try parse([legacy,invalid])?.tag,"ios-build-50-b111")
        let installed=try XCTUnwrap(parse([stable])).version
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:installed,latest:try parse([legacy,stable])),.current)
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:installed,latest:try parse([legacy,later,stable])),.outdated)
        XCTAssertNil(try parse([
            release("v0.4.24","0.4.23",122,62),
            release("v0.4.23-beta.2","0.4.23",122,63,false),
            release("v0.4.23","0.4.23",122,64,true),
            release("v00.4.23","0.4.23",122,65),
            release("v0.4.23-beta.0","0.4.23",122,66,true),
            release("v0.4.23","0.4.23",122,67,false,true),
            release("v0.4.23","0.4.23",122,68,false,false,"bad"),
            release("v0.4.23","0.4.23",107,69)
        ]))
        var missing=stable
        missing["assets"]=(stable["assets"] as! [[String:Any]]).prefix(1).map{$0}
        XCTAssertNil(try parse([missing]))
    }

    func testMultipleBuildsUnderOneVersionTag()throws {
        let digest="sha256:"+String(repeating:"a",count:64)
        func pair(_ build:Int,_ id:Int)->[[String:Any]] {
            let name="GarlicTransfer-iOS-0.4.23-b\(build).ipa"
            return [["id":id,"name":name,"state":"uploaded","size":1024,"digest":digest],
                    ["id":id+1000,"name":name+".sha256","state":"uploaded","size":96,"label":"SHA-256 checksum (build \(build), run \(id))"]]
        }
        let assets=pair(367,1)+pair(369,2)+[["id":3,"name":"GarlicTransfer-iOS-0.4.23-b370.ipa","state":"uploaded","size":1024,"digest":digest]]
        let data=try JSONSerialization.data(withJSONObject:[["tag_name":"v0.4.23","draft":false,"prerelease":false,"assets":assets]])
        let result=try XCTUnwrap(AppUpdateCheck.latestPublicBuild(data))
        XCTAssertEqual(result.version.build,369)
        XCTAssertEqual(result.assetName,"GarlicTransfer-iOS-0.4.23-b369.ipa")
        XCTAssertTrue(result.isNewer(than:try XCTUnwrap(AppBuildVersion(version:"0.4.23",build:367))))
    }
    func testPublicPublishingPreviewRequest()throws {
        let draft=try XCTUnwrap(PublicPublishingDraft(version:"0.4.23",build:"369",notes:"Fixed queue display",updateREADME:true))
        let request=try ActionsUpdateCheck.publicReleaseRequest(.stable,draft:draft,preview:true,token:"synthetic-token")
        let body=try XCTUnwrap(JSONSerialization.jsonObject(with:try XCTUnwrap(request.httpBody)) as? [String:Any])
        XCTAssertEqual(body["ref"] as? String,"release/public-candidate")
        XCTAssertEqual((body["inputs"] as? [String:String])?["preview_only"],"true")
        XCTAssertEqual((body["inputs"] as? [String:String])?["prepare_public_build"],"false")
        let preparation=try ActionsUpdateCheck.publicReleaseRequest(.stable,draft:draft,preview:false,prepare:true,token:"synthetic-token")
        let prepared=try XCTUnwrap(JSONSerialization.jsonObject(with:try XCTUnwrap(preparation.httpBody)) as? [String:Any])
        XCTAssertEqual(prepared["ref"] as? String,"release/public-candidate")
        XCTAssertEqual((prepared["inputs"] as? [String:String])?["prepare_public_build"],"true")
        XCTAssertThrowsError(try ActionsUpdateCheck.publicReleaseRequest(.stable,draft:draft,preview:false,token:"synthetic-token"))
        XCTAssertThrowsError(try ActionsUpdateCheck.publicReleaseRequest(.stable,draft:draft,preview:true,prepare:true,token:"synthetic-token"))
        XCTAssertNil(PublicPublishingDraft(version:"00.4.23",build:"369",notes:"",updateREADME:true))
        XCTAssertNil(PublicPublishingDraft(version:"0.4.23",build:"107",notes:"",updateREADME:true))
        XCTAssertNil(PublicPublishingDraft(version:"0.4.23",build:"369",notes:"<!-- injected -->",updateREADME:true))
    }
    func testActionsChannelRequests()throws {
        let main=ActionsUpdateCheck.runsPath(channel:.main)
        let candidate=ActionsUpdateCheck.runsPath(channel:.candidate)
        XCTAssertTrue(main.contains("branch=main&"))
        XCTAssertTrue(candidate.contains("branch=release%2Fpublic-candidate&"))
        XCTAssertTrue(candidate.contains("event=push&"))
        XCTAssertTrue(candidate.contains("status=success&"))
        XCTAssertNotEqual(main,candidate)
    }
    func testActionsMetadata()throws {
        let version=try XCTUnwrap(ActionsUpdateCheck.versionFromProject(Data("MARKETING_VERSION: 0.4.98\nCURRENT_PROJECT_VERSION: 109\n".utf8)))
        XCTAssertEqual(version.build,109)
        let digest="sha256:"+String(repeating:"a",count:64)
        let json=try JSONSerialization.data(withJSONObject:["artifacts":[
            ["id":5,"name":"GarlicTransfer-iOS-0.4.98","size_in_bytes":1024,"expired":false,"digest":digest],
            ["id":6,"name":"GarlicTransfer-iOS-0.4.98","size_in_bytes":1024,"expired":true,"digest":digest]
        ]])
        let result=try XCTUnwrap(ActionsUpdateCheck.artifactBuild(json,version:version,run:4))
        XCTAssertEqual(result.artifactID,5)
        XCTAssertFalse(result.supportsDirectSigner)
        XCTAssertTrue(result.isActionsArtifact)
        XCTAssertTrue(result.isPrerelease)
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:version,latest:result),.devBuild)
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:AppBuildVersion(version:"0.4.97",build:108),latest:result),.outdated)
        XCTAssertEqual(result.page.path,"/jxz4y/GarlicTransfer-iOS/actions/runs/4")
        XCTAssertThrowsError(try ActionsUpdateCheck.validatedStorageURL("https://example.org/archive"))
        XCTAssertNoThrow(try ActionsUpdateCheck.validatedStorageURL("https://example.blob.core.windows.net/archive?sig=example"))
    }

    func testActionsBuildNumberAcrossMarketingVersionReset()throws {
        let previous=try XCTUnwrap(AppBuildVersion(version:"0.4.151",build:358))
        let current=try XCTUnwrap(AppBuildVersion(version:"0.4.23",build:359))
        let digest="sha256:"+String(repeating:"a",count:64)
        let json=try JSONSerialization.data(withJSONObject:["artifacts":[
            ["id":5,"name":"GarlicTransfer-iOS-0.4.23","size_in_bytes":1024,"expired":false,"digest":digest]
        ]])
        let action=try XCTUnwrap(ActionsUpdateCheck.artifactBuild(json,version:current,run:271))
        XCTAssertTrue(action.isNewer(than:previous))
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:previous,latest:action),.outdated)
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:current,latest:action),.devBuild)
        let future=try XCTUnwrap(AppBuildVersion(version:"0.4.23",build:360))
        XCTAssertFalse(action.isNewer(than:future))
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:future,latest:action),.newerUnpublished)
        let ambiguous=try XCTUnwrap(AppBuildVersion(version:"0.4.151",build:359))
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:ambiguous,latest:action),.unknown)
        var publicBuild=action
        publicBuild.isActionsArtifact=false
        XCTAssertFalse(publicBuild.isNewer(than:previous))
        XCTAssertEqual(InstalledReleaseStatus.resolve(installed:previous,latest:publicBuild),.newerUnpublished)
    }

    func testRawActionsIPASelection()throws {
        let version=try XCTUnwrap(AppBuildVersion(version:"0.4.100",build:118))
        let digest="sha256:"+String(repeating:"c",count:64)
        let data=try JSONSerialization.data(withJSONObject:["artifacts":[
            ["id":1,"name":"GarlicTransfer-iOS-0.4.100","size_in_bytes":2000,"expired":false,"digest":digest],
            ["id":2,"name":version.ipaFilename,"size_in_bytes":1900,"expired":false,"digest":digest],
            ["id":3,"name":version.ipaFilename,"size_in_bytes":1900,"expired":true,"digest":digest],
            ["id":4,"name":version.ipaFilename,"size_in_bytes":1900,"expired":false,"digest":"bad"],
            ["id":5,"name":"GarlicTransfer-iOS-0.4.99.ipa","size_in_bytes":1900,"expired":false,"digest":digest]
        ]])
        let result=try XCTUnwrap(ActionsUpdateCheck.artifactBuild(data,version:version,run:99))
        XCTAssertEqual(result.artifactID,1)
        XCTAssertEqual(result.rawIPAArtifactID,2)
        XCTAssertEqual(result.digest,digest)
        XCTAssertTrue(result.supportsDirectSigner)
    }
}
