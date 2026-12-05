import Foundation
import GarlicCore

enum GameTitles {
    static let index:GameTitleIndex = {
        let url=Bundle.main.url(forResource:"PS5Names",withExtension:"tsv")
        let text=url.flatMap{try? String(contentsOf:$0,encoding:.utf8)} ?? ""
        return GameTitleIndex(tsv:text)
    }()
    static let coverCatalogue:[String:GameCoverCatalog.Title] = {
        guard let file=Bundle.main.url(forResource:"PS5CoverCatalog",withExtension:"json"),
              let bytes=try? Data(contentsOf:file) else{return [:]}
        return GameCoverCatalog.decode(bytes)
    }()
    static func regionMatch(_ id:String,source:String)->DestinationTitles.RegionMatch {
        DestinationTitles.regionMatch(id,source:source,index:index,concepts:coverCatalogue)
    }
    static func name(_ id:String)->String {index.name(for:id) ?? coverCatalogue[id]?.name ?? "Unknown game"}
}
