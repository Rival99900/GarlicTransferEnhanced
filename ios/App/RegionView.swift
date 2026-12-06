import SwiftUI
import Foundation
import UniformTypeIdentifiers
import GarlicCore

@MainActor struct RegionView:View {
    @Environment(\.garlicScreenPalette) private var palette
    private enum SampleChoice:Hashable {case local(UUID), file(URL)}
    @AppStorage("privacyMode") private var privacyMode=false
    @ObservedObject var model:Model
    let onQueued:()->Void
    @Environment(\.dismiss) private var dismiss
    @State private var source:UUID?
    @State private var sourceInfo:SaveOwner.RegionSample?
    @State private var loadedSource:UUID?
    @State private var sourceError=""
    @State private var sourceLoading=false
    @State private var account:UUID?
    @State private var initializedAccount=false
    @State private var manual=""
    @State private var title=""
    @State private var sampleChoice:SampleChoice?
    @State private var sampleInfo:SaveOwner.RegionSample?
    @State private var loadedSample:SampleChoice?
    @State private var sampleError=""
    @State private var sampleLoading=false
    @State private var manualKey:Data?
    @State private var manualKeyTitle=""
    @State private var importing=false
    @State private var importingZIP=false
    @State private var advanced=false
    @State private var useDestinationSample=false
    @State private var confirmSimple=false
    @State private var confirmedDestination=false
    @State private var error=""
    private var target:String {model.psnAccounts.accounts.first{$0.id==account}?.accountID ?? manual.trimmingCharacters(in:.whitespacesAndNewlines).lowercased()}
    private var normalized:String {title.trimmingCharacters(in:.whitespacesAndNewlines).uppercased()}
    private var candidates:[Item] {model.items.filter{$0.operation == .decrypt && $0.phase=="done" && model.resultURL($0) != nil}}
    private var localSample:Binding<UUID?> {
        Binding(get:{
            if case .local(let id)?=sampleChoice{return id}
            return nil
        },set:{id in
            sampleInfo=nil;sampleError="";manualKey=nil;error=""
            sampleChoice=id.map{.local($0)}
        })
    }
    private var selectedKey:Data? {
        if let sampleInfo,loadedSample==sampleChoice,sampleInfo.titleID==normalized {return sampleInfo.keystone}
        if manualKeyTitle==normalized{return manualKey}
        return nil
    }
    private var destinationMatch:DestinationTitles.RegionMatch {
        guard let sourceInfo else{return .invalid}
        return GameTitles.regionMatch(normalized,source:sourceInfo.titleID)
    }
    private var validDestination:Bool {
        destinationMatch.allowsConversion(confirmed:confirmedDestination)
    }
    private var ready:Bool {
        guard let source,loadedSource==source,let sourceInfo,sourceInfo.titleID != normalized,
              candidates.contains(where:{$0.id==source}) else{return false}
        if useDestinationSample {
            if case .local(let id)?=sampleChoice {
                guard id != source,candidates.contains(where:{$0.id==id}) else{return false}
            }
            guard selectedKey != nil,!sampleLoading else{return false}
        }
        return validDestination && AccountID.valid(target) && !sourceLoading && model.canManageSaves
    }
    private func saveLabel(_ item:Item)->String {
        let originals=Dictionary(model.downloadedFiles.map{($0.id,$0.title)},uniquingKeysWith:{first,_ in first})
        let items=Dictionary(model.items.map{($0.id,$0)},uniquingKeysWith:{first,_ in first})
        if let id=SaveGameGrouping.resolve(item.id,target:{items[$0]?.targetTitleID},parent:{items[$0]?.sourceResultID},original:{originals[$0]}) {
            return GameTitles.name(id)+" ("+id+") · "+item.filename
        }
        return item.filename
    }
    @ViewBuilder private func regionLabels(_ entry:RegionCatalog.Entry)->some View {
        VStack(alignment:.leading,spacing:3) {
            if !entry.storefronts.isEmpty {
                Text("Verified storefronts").garlicFont(.caption).foregroundStyle(.secondary)
                ForEach(entry.storefronts,id:\.self) { region in
                    HStack(spacing:6) {
                        Text(region.flag).accessibilityHidden(true)
                        Text(LocalizedStringKey(region.label))
                    }
                }
            }
            if entry.storefronts.isEmpty || !entry.storefronts.contains(entry.region) {
                HStack(spacing:6) {
                    Text(entry.region.flag).accessibilityHidden(true)
                    Text(LocalizedStringKey(entry.region.label))
                }
            }
        }
    }
    private func queueConversion() {
        guard ready,let source else{return}
        let key=useDestinationSample ? selectedKey : nil
        guard !useDestinationSample || key != nil else{return}
        model.operation = .encrypt
        model.queueHandoff([source],operation:.encrypt,target:target,region:normalized,keystone:key,regionConfirmed:confirmedDestination)
        onQueued()
    }
    var body:some View {
        NavigationStack {
            Form {
                Group {
                Section("Original save") {
                    Picker("Save",selection:$source) {
                        Text("Choose a decrypted result").tag(nil as UUID?)
                        ForEach(candidates) {item in Text(privacyMode ? "Save "+String(item.id.uuidString.prefix(8)) : saveLabel(item)).tag(Optional(item.id))}
                    }
                    if candidates.isEmpty {Text("Decrypt a save first.")}
                    if sourceLoading {ProgressView()}
                    if let sourceInfo {
                        Text(GameTitles.name(sourceInfo.titleID)+" ("+sourceInfo.titleID+")").font(.caption).foregroundStyle(.secondary)
                        if let entry=GameTitles.regions.entry(for:sourceInfo.titleID) {
                            regionLabels(entry).garlicFont(.caption).foregroundStyle(.secondary)
                            if entry.displayRegions.count>1 {
                                Text("Same PPSA across storefronts; no ReRegion needed for that ID.").garlicFont(.caption).foregroundStyle(.secondary)
                            }
                        }
                    }
                    if !sourceError.isEmpty {Text(LocalizedStringKey(privacyMode ? "Hidden in Privacy mode" : sourceError)).garlicFont(.caption).foregroundStyle(.orange)}
                }
                Section("Destination region") {
                    if let info=sourceInfo,loadedSource==source,!sourceLoading {
                        let variants=GameTitles.regions.alternatives(for:info.titleID)
                        if variants.isEmpty {
                            Text("No regional variants found.").garlicFont(.caption).foregroundStyle(.secondary)
                        } else {
                            Text("Available destination regions").garlicFont(.subheadline,weight:.semibold)
                            ForEach(variants) { variant in
                                Button {
                                    title=variant.id
                                } label:{
                                    HStack(spacing:12) {
                                        VStack(alignment:.leading,spacing:4) {
                                            regionLabels(variant).foregroundStyle(.primary)
                                            Text(variant.name).garlicFont(.caption).foregroundStyle(.secondary)
                                            Text(variant.id).font(.caption.monospaced()).foregroundStyle(.secondary)
                                        }
                                        Spacer()
                                        Image(systemName:normalized==variant.id ? "checkmark.circle.fill" : "circle")
                                            .foregroundStyle(normalized==variant.id ? Color.accentColor : Color.secondary)
                                    }.contentShape(Rectangle())
                                }.buttonStyle(.plain).disabled(model.busy)
                                    .accessibilityAddTraits(normalized==variant.id ? .isSelected : [])
                            }
                        }
                    }
                    Text("Manual title entry").garlicFont(.caption).foregroundStyle(.secondary)
                    DestinationTitleField(model:model,title:$title,sourceTitle:sourceInfo?.titleID,strictRelated:true)
                        .disabled(sourceInfo==nil || sourceLoading)
                    if !normalized.isEmpty,sourceInfo != nil {
                        switch destinationMatch {
                        case .matching:
                            Label("Matching game title",systemImage:"checkmark.circle.fill").garlicFont(.caption).foregroundStyle(.green)
                        case .review:
                            Text("Possible regional variant. Verify the game and destination ID.").garlicFont(.caption).foregroundStyle(.orange)
                            Toggle("I verified the destination title ID",isOn:$confirmedDestination)
                        case .unverified:
                            Text("Title not verified by the catalogue. Double-check the destination ID.").garlicFont(.caption).foregroundStyle(.orange)
                            Toggle("I verified the destination title ID",isOn:$confirmedDestination)
                        case .differentGame:
                            Text("This title may be a different game or edition. Verify the destination before continuing.").garlicFont(.caption).foregroundStyle(.orange)
                            Toggle("I verified the destination title ID",isOn:$confirmedDestination)
                        case .invalid:
                            Text("Choose a different regional title ID.").garlicFont(.caption).foregroundStyle(.orange)
                        }
                    }
                }
                Section("Compatibility") {
                    Toggle("Use destination sample",isOn:$useDestinationSample)
                    Text("Off: changes the title metadata and keeps the original keystone. On: uses the destination region’s keystone for games that need it.").garlicFont(.caption).foregroundStyle(.secondary)
                }
                if useDestinationSample {
                Section("Destination sample save") {
                    Picker("Save",selection:localSample) {
                        Text("Choose a decrypted result").tag(nil as UUID?)
                        ForEach(candidates.filter{$0.id != source}) {item in
                            Text(privacyMode ? "Save "+String(item.id.uuidString.prefix(8)) : saveLabel(item)).tag(Optional(item.id))
                        }
                    }
                    Button("Import decrypted sample ZIP") {importingZIP=true;importing=true}
                    if sampleLoading {ProgressView()}
                    if let sampleInfo {
                        Label(GameTitles.name(sampleInfo.titleID)+" ("+sampleInfo.titleID+")",systemImage:sampleInfo.titleID==normalized ? "checkmark.circle.fill" : "exclamationmark.circle")
                            .garlicFont(.caption).foregroundStyle(sampleInfo.titleID==normalized ? Color.green : Color.orange)
                        if sampleInfo.titleID != normalized {
                            Text("The sample save does not match the destination title ID.").garlicFont(.caption).foregroundStyle(.orange)
                            Button("Use sample title ID") {title=sampleInfo.titleID}
                        } else {
                            Text("Destination keystone extracted automatically.").garlicFont(.caption).foregroundStyle(.secondary)
                        }
                    }
                    if !sampleError.isEmpty {Text(LocalizedStringKey(privacyMode ? "Hidden in Privacy mode" : sampleError)).garlicFont(.caption).foregroundStyle(.orange)}
                    Text("Create a save in the destination game, download and decrypt it, then choose it here. The original save is not replaced.").garlicFont(.caption).foregroundStyle(.secondary)
                    DisclosureGroup("Advanced",isExpanded:$advanced) {
                        Button("Choose destination keystone") {importingZIP=false;importing=true}
                            .disabled(destinationMatch == .invalid)
                        if manualKey != nil && manualKeyTitle==normalized {Label("Manual keystone selected",systemImage:"checkmark.circle.fill").foregroundStyle(.green)}
                        Text("Use the destination region's own 96- or 1024-byte PS5 keystone. Compatibility is game-dependent.").garlicFont(.caption)
                    }
                }
                }
                Section("Target account") {
                    Picker("Account",selection:$account) {
                        Text("Enter manually").tag(nil as UUID?)
                        ForEach(model.psnAccounts.accounts) {a in Text(model.privacyAccountName(a,enabled:privacyMode)).tag(Optional(a.id))}
                    }
                    if account==nil {PrivacyTextField("16-character Account ID",text:limitedAccountIDBinding($manual)).textInputAutocapitalization(.never).autocorrectionDisabled()}
                }
                Section {
                    Button("Convert & Encrypt Save") {
                        if useDestinationSample {queueConversion()}
                        else {confirmSimple=true}
                    }.disabled(!ready)
                    Text("Creates a separate prepared archive and queues normal encryption. Original files are unchanged. ReRegion is experimental.").garlicFont(.caption)
                    Label("Remember to resign the converted save to your PSN account if needed before uploading to your PS5.",systemImage:"exclamationmark.circle").garlicFont(.caption).foregroundStyle(.orange)
                    if !error.isEmpty {Text(LocalizedStringKey(privacyMode ? "Hidden in Privacy mode" : error)).foregroundStyle(.orange)}
                }
                }.listRowBackground(palette.card)
            }.garlicListBackground(palette.background)
            .confirmationDialog("Convert without a destination sample?",isPresented:$confirmSimple,titleVisibility:.visible) {
                Button("Convert & Encrypt Save"){queueConversion()}
                Button("Cancel",role:.cancel){}
            } message:{
                Text("This experimental mode keeps the original keystone. Some games need a destination sample or additional conversion and may not load the result. Keep your original save.")
            }
            .navigationTitle("ReRegion")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){dismiss()}}}
            .fileImporter(isPresented:$importing,allowedContentTypes:importingZIP ? [.zip] : [.item],allowsMultipleSelection:false){result in
                do {
                    guard let url=try result.get().first else{return}
                    if importingZIP {
                        sampleInfo=nil;sampleError="";manualKey=nil;error=""
                        sampleChoice = .file(url)
                        return
                    }
                    let access=url.startAccessingSecurityScopedResource()
                    defer{if access{url.stopAccessingSecurityScopedResource()}}
                    guard let size=try url.resourceValues(forKeys:[.fileSizeKey]).fileSize,[96,1024].contains(size) else{throw WorkerError.invalid("Choose a 96- or 1024-byte keystone")}
                    let bytes=try Data(contentsOf:url)
                    guard bytes.count==size else{throw WorkerError.invalid("Keystone changed")}
                    sampleChoice=nil;sampleInfo=nil;sampleError=""
                    manualKey=bytes;manualKeyTitle=normalized;error=""
                } catch {if importingZIP {sampleError=error.localizedDescription} else {manualKey=nil;self.error=error.localizedDescription}}
            }
        }
        .onAppear {
            if !initializedAccount {
                account=model.psnAccounts.defaultID
                initializedAccount=true
            }
        }
        .onChange(of:source) {_,_ in
            title="";sampleChoice=nil;sampleInfo=nil;manualKey=nil;manualKeyTitle="";confirmedDestination=false
        }
        .onChange(of:normalized) {_,_ in manualKey=nil;manualKeyTitle="";confirmedDestination=false}
        .onChange(of:sampleChoice) {_,_ in confirmedDestination=false}
        .onChange(of:useDestinationSample) {_,_ in confirmedDestination=false}
        .task(id:source) {
            sourceInfo=nil;loadedSource=nil;sourceError="";sourceLoading=false
            guard let id=source,let item=candidates.first(where:{$0.id==id}),let url=model.resultURL(item) else{return}
            sourceLoading=true
            do {
                let info=try await Task.detached(priority:.utility){try SaveOwner.regionSample(at:url)}.value
                guard !Task.isCancelled,source==id else{return}
                sourceInfo=info;loadedSource=id
            } catch {guard !Task.isCancelled,source==id else{return};sourceError=error.localizedDescription}
            if !Task.isCancelled,source==id {sourceLoading=false}
        }
        .task(id:sampleChoice) {
            sampleInfo=nil;loadedSample=nil;sampleError="";sampleLoading=false
            guard let choice=sampleChoice else{return}
            let url:URL
            switch choice {
            case .local(let id):
                guard let item=candidates.first(where:{$0.id==id}),let local=model.resultURL(item) else{return}
                url=local
            case .file(let file):url=file
            }
            sampleLoading=true
            do {
                let info=try await Task.detached(priority:.utility){
                    let access=url.startAccessingSecurityScopedResource()
                    defer{if access{url.stopAccessingSecurityScopedResource()}}
                    return try SaveOwner.regionSample(at:url)
                }.value
                guard !Task.isCancelled,sampleChoice==choice else{return}
                sampleInfo=info;loadedSample=choice
                if normalized.isEmpty {title=info.titleID}
            } catch {guard !Task.isCancelled,sampleChoice==choice else{return};sampleError=error.localizedDescription}
            if !Task.isCancelled,sampleChoice==choice {sampleLoading=false}
        }
    }
}
@MainActor struct UploadReviewView:View {
    @Environment(\.garlicScreenPalette) private var palette
    @AppStorage("privacyMode") private var privacyMode=false
    @ObservedObject var model:Model
    @Environment(\.dismiss) private var dismiss
    private var candidates:[Item] {model.items.filter{$0.phase=="done" && $0.operation != .decrypt}}
    @State private var selected:Set<UUID>=[]
    @State private var initializedSelection=false
    @State private var expandedOriginalGames:Set<String>=[]
    @State private var expandedUsers:Set<String>=[]
    @State private var expandedDates:Set<String>=[]
    private var originals:[DownloadedFile] {model.downloadedFiles.filter{SaveOwner.validTitle($0.title)}.sorted{
        ($0.downloadedAt ?? .distantPast) > ($1.downloadedAt ?? .distantPast)
    }}
    private var originalIDs:Set<UUID> {Set(originals.map(\.id))}
    private var restoringOriginals:Bool {!selected.isDisjoint(with:originalIDs)}
    private var candidateIDs:Set<UUID> {Set(candidates.map(\.id)).union(originalIDs)}
    @State private var confirmOriginalRestore=false
    @State private var ps5Error=""
    @State private var destinationTitle=""
    @State private var confirmExisting=false
    @State private var inspectedSelection:Set<UUID>=[]
    @State private var detectedTitles:[UUID:String]=[:]
    @State private var manualDestination=false
    @State private var confirmedOverride=false
    private var selectedOriginals:[DownloadedFile] {originals.filter{selected.contains($0.id)}}
    private var selectionInspected:Bool {restoringOriginals || inspectedSelection==selected}
    private var selectionTitles:[UUID:String] {
        if restoringOriginals {
            return Dictionary(uniqueKeysWithValues:selectedOriginals.compactMap{file in
                SaveGameGrouping.titleID(file.title).map{(file.id,$0)}
            })
        }
        return inspectedSelection==selected ? detectedTitles : [:]
    }
    private var knownTitles:Set<String> {Set(selectionTitles.values)}
    private var automaticTitle:String? {
        guard !selected.isEmpty,selectionInspected,selectionTitles.count==selected.count,knownTitles.count==1 else{return nil}
        return knownTitles.first
    }
    private var effectiveDestination:String {
        if restoringOriginals || !manualDestination {return automaticTitle ?? ""}
        return destinationTitle
    }
    private var normalizedDestination:String {effectiveDestination.trimmingCharacters(in:.whitespacesAndNewlines).uppercased()}
    private var overrideMismatch:Bool {SaveOwner.validTitle(normalizedDestination) && knownTitles.contains(where:{$0 != normalizedDestination})}
    private var readinessReasons:[String] {
        var reasons=model.uploadBlockers(selected)
        guard !selected.isEmpty else{return reasons}
        if !selectionInspected {return reasons}
        if knownTitles.count>1 {reasons.append("Select saves for one game at a time.")}
        else if !SaveOwner.validTitle(normalizedDestination) {
            reasons.append("Enter the destination PS5 title ID (PPSA followed by five digits) for imported or re-signed saves.")
        } else if overrideMismatch && !confirmedOverride {
            reasons.append("Confirm the manual destination title before transferring.")
        }
        if restoringOriginals {
            if Set(selectedOriginals.map{$0.owner.lowercased()}).count>1 ||
                Set(selectedOriginals.compactMap{$0.sourceAccountID?.lowercased()}).count>1 {
                reasons.append("Original save account does not match the destination console user.")
            }
        } else {
            let results=candidates.filter{selected.contains($0.id)}
            if results.contains(where:{!AccountID.valid($0.account) || model.resultURL($0)==nil}) {
                reasons.append("Missing encrypted result or target account.")
            }
        }
        return reasons
    }
    private var readyDestination:Bool {selectionInspected && readinessReasons.isEmpty && (!restoringOriginals || !overrideMismatch)}
    private var editableDestination:Binding<String> {
        Binding(get:{effectiveDestination},set:{value in
            manualDestination=true;confirmedOverride=false;destinationTitle=value
        })
    }
    private struct UploadChoice<Entry:Identifiable> where Entry.ID == UUID {
        let entry:Entry
        let game:String
        let ownerKey:String
        let ownerName:String
        let session:String
        let date:Date?
        let name:String
    }
    private struct UploadDateGroup<Entry:Identifiable>:Identifiable where Entry.ID == UUID {
        let id:String
        let date:Date?
        let entries:[Entry]
    }
    private struct UploadUserGroup<Entry:Identifiable>:Identifiable where Entry.ID == UUID {
        let id:String
        let name:String
        let dates:[UploadDateGroup<Entry>]
        var ids:Set<UUID> {Set(dates.flatMap{$0.entries.map(\.id)})}
    }
    private struct UploadGameGroup<Entry:Identifiable>:Identifiable where Entry.ID == UUID {
        let id:String
        let users:[UploadUserGroup<Entry>]
        var title:String {id == "imported" ? "Imported saves" : GameTitles.name(id)}
    }
    private func fileDate(_ url:URL?)->Date? {
        guard let url else{return nil}
        return try? url.resourceValues(forKeys:[.contentModificationDateKey]).contentModificationDate
    }
    private func downloadSession(_ file:DownloadedFile)->String {
        file.downloadSelectionID?.uuidString ?? model.downloadedURL(file).deletingLastPathComponent().lastPathComponent
    }
    private func groups<Entry>(_ choices:[UploadChoice<Entry>])->[UploadGameGroup<Entry>] where Entry:Identifiable,Entry.ID == UUID {
        Dictionary(grouping:choices,by:\.game).map { game,values in
            let users=Dictionary(grouping:values,by:\.ownerKey).map { owner,rows in
                let dates=Dictionary(grouping:rows,by:\.session).map { session,entries in
                    let sorted=entries.sorted {
                        let order=$0.name.localizedStandardCompare($1.name)
                        return order == .orderedSame ? $0.entry.id.uuidString<$1.entry.id.uuidString : order == .orderedAscending
                    }
                    return UploadDateGroup(id:session,date:entries.compactMap(\.date).min(),entries:sorted.map(\.entry))
                }.sorted {
                    let a=$0.date ?? .distantPast,b=$1.date ?? .distantPast
                    return a==b ? $0.id<$1.id : a>b
                }
                let name=rows.map(\.ownerName).sorted().first ?? model.localized("Unknown user")
                return UploadUserGroup(id:owner,name:name,dates:dates)
            }.sorted {
                let order=$0.name.localizedStandardCompare($1.name)
                return order == .orderedSame ? $0.id<$1.id : order == .orderedAscending
            }
            return UploadGameGroup(id:game,users:users)
        }.sorted {
            let order=$0.title.localizedStandardCompare($1.title)
            return order == .orderedSame ? $0.id<$1.id : order == .orderedAscending
        }
    }
    private var processedGroups:[UploadGameGroup<Item>] {
        let files=Dictionary(model.downloadedFiles.map{($0.id,$0)},uniquingKeysWith:{first,_ in first})
        let items=Dictionary(model.items.map{($0.id,$0)},uniquingKeysWith:{first,_ in first})
        return groups(candidates.map { item in
            let title=SaveGameGrouping.resolve(item.id,target:{items[$0]?.targetTitleID},parent:{items[$0]?.sourceResultID},original:{files[$0]?.title}) ?? "imported"
            var parent=item.sourceResultID,seen=Set<UUID>(),source:DownloadedFile?
            while let id=parent,seen.insert(id).inserted {
                if let file=files[id] {source=file;break}
                parent=items[id]?.sourceResultID
            }
            let session=SaveGameGrouping.sessionKey(id:item.id,importSession:item.importSessionID,batch:item.batchID,originalSelection:source.map{downloadSession($0)})
            // Keep accounts and operations separate even within one processing session.
            let kind=item.operation == .encrypt ? "encrypt" : "resign"
            let account=item.account.lowercased()
            let valid=AccountID.valid(account) && account != "0000000000000000"
            let ownerKey=valid ? "account:"+account : "unknown:"+item.id.uuidString
            let savedName=model.psnAccounts.accounts.first(where:{$0.accountID.lowercased()==account})?.name
            let sourceName=source.flatMap{$0.sourceAccountID?.lowercased()==account ? $0.displayOwner : nil}
            let ownerName=valid ? (savedName ?? sourceName ?? account) : model.localized("Unknown user")
            return UploadChoice(entry:item,game:title,ownerKey:ownerKey,ownerName:ownerName,session:session+":"+account+":"+kind,date:item.importedAt ?? item.completedAt ?? fileDate(model.resultURL(item)),name:item.filename)
        })
    }
    private var originalGroups:[UploadGameGroup<DownloadedFile>] {
        groups(originals.map { file in
            let url=model.downloadedURL(file)
            let folderDate=(try? url.deletingLastPathComponent().resourceValues(forKeys:[.creationDateKey]))?.creationDate
            let ownerKey="console:"+(file.sourceHostID?.lowercased() ?? "unknown")+":"+file.owner.lowercased()+":"+(file.sourceAccountID?.lowercased() ?? "unknown")
            return UploadChoice(entry:file,game:SaveGameGrouping.titleID(file.title) ?? "imported",ownerKey:ownerKey,ownerName:file.displayOwner,session:url.deletingLastPathComponent().path+":"+file.owner.lowercased(),date:file.downloadedAt ?? folderDate ?? fileDate(url),name:file.name)
        })
    }
    private func changeSelection(_ ids:Set<UUID>,select:Bool,original:Bool) {
        guard !model.busy else{return}
        if select {
            if original {selected.formIntersection(originalIDs)}
            else {selected.subtract(originalIDs)}
            selected.formUnion(ids)
        } else {selected.subtract(ids)}
    }
    private func gameHeader(_ id:String,title:String)->some View {
        VStack(alignment:.leading,spacing:3) {
            if id=="imported" {Text("Imported saves").garlicFont(.headline)}
            else {
                Text(title).garlicFont(.headline)
                Text(id).garlicFont(.caption).foregroundStyle(.secondary)
            }
        }
        .foregroundStyle(.primary)
    }
    private func userHeader<Entry>(_ user:UploadUserGroup<Entry>,number:Int)->some View where Entry:Identifiable,Entry.ID == UUID {
        let count=user.ids.intersection(selected).count
        return VStack(alignment:.leading,spacing:3) {
            Label {
                if privacyMode {Text("User \(number)")}
                else {Text(user.name)}
            } icon:{Image(systemName:"person.crop.circle")}
                .garlicFont(.headline)
            Text("\(count) of \(user.ids.count) saves selected").garlicFont(.caption).foregroundStyle(.secondary)
        }
    }
    private func dateHeader(_ date:Date?,ids:Set<UUID>,original:Bool,key:String)->some View {
        let count=ids.intersection(selected).count
        let all=count==ids.count
        let expanded=expandedDates.contains(key)
        return HStack {
            Button {
                if expanded {expandedDates.remove(key)} else {expandedDates.insert(key)}
            } label:{
                HStack(spacing:8) {
                    Image(systemName:expanded ? "chevron.down" : "chevron.right")
                        .garlicFont(.caption,weight:.semibold).foregroundStyle(.tint)
                        .accessibilityHidden(true)
                    VStack(alignment:.leading,spacing:3) {
                        if let date {Text(date.formatted(date:.abbreviated,time:.shortened)).garlicFont(.subheadline,weight:.semibold)}
                        else {Text("Unknown date").garlicFont(.subheadline,weight:.semibold)}
                        Text("\(count) of \(ids.count) saves selected").garlicFont(.caption).foregroundStyle(.secondary)
                    }
                    Spacer(minLength:0)
                }.foregroundStyle(.primary).frame(minHeight:44).contentShape(Rectangle())
            }.buttonStyle(.borderless)
            Button {
                changeSelection(ids,select:!all,original:original)
            } label:{
                Label(all ? "Deselect all" : "Select all",systemImage:all ? "checkmark.square.fill" : (count>0 ? "minus.square.fill" : "square"))
                    .garlicFont(.subheadline)
            }.buttonStyle(.borderless).disabled(model.busy || ids.isEmpty)
        }
    }

    private func userExpansion(_ key:String)->Binding<Bool> {
        Binding(get:{expandedUsers.contains(key)},set:{value in
            if value {expandedUsers.insert(key)} else {expandedUsers.remove(key)}
        })
    }

    private func originalGameExpansion(_ id:String)->Binding<Bool> {
        Binding(get:{expandedOriginalGames.contains(id)},set:{value in
            if value {expandedOriginalGames.insert(id)} else {expandedOriginalGames.remove(id)}
        })
    }

    private func groupedUsers<Entry,Row:View>(_ game:UploadGameGroup<Entry>,original:Bool,numbers:[String:Int],@ViewBuilder row:@escaping (Entry)->Row)->some View where Entry:Identifiable,Entry.ID == UUID {
        ForEach(game.users) {user in
            let userKey=(original ? "original:" : "processed:")+game.id+"|"+user.id
            DisclosureGroup(isExpanded:userExpansion(userKey)) {
                ForEach(user.dates) {batch in
                    let dateKey=userKey+"|"+batch.id
                    dateHeader(batch.date,ids:Set(batch.entries.map(\.id)),original:original,key:dateKey)
                    if expandedDates.contains(dateKey) {
                        ForEach(batch.entries) {entry in
                            row(entry).padding(.leading,12)
                        }
                    }
                }
            } label:{
                userHeader(user,number:numbers[user.id] ?? 1)
            }
        }
    }

    private func groupedSaves<Entry,Row:View>(_ games:[UploadGameGroup<Entry>],original:Bool,@ViewBuilder row:@escaping (Entry)->Row)->some View where Entry:Identifiable,Entry.ID == UUID {
        let ownerKeys=Set(games.flatMap{$0.users.map(\.id)}).sorted()
        let numbers=Dictionary(uniqueKeysWithValues:ownerKeys.enumerated().map{($0.element,$0.offset+1)})
        return ForEach(games) {game in
            if original && games.count>1 {
                let ids=game.users.reduce(into:Set<UUID>()){$0.formUnion($1.ids)}
                DisclosureGroup(isExpanded:originalGameExpansion(game.id)) {
                    groupedUsers(game,original:original,numbers:numbers,row:row)
                } label:{
                    VStack(alignment:.leading,spacing:3) {
                        gameHeader(game.id,title:game.title)
                        Text("\(ids.intersection(selected).count) of \(ids.count) saves selected")
                            .garlicFont(.caption).foregroundStyle(.secondary)
                    }
                }
            } else {
                gameHeader(game.id,title:game.title)
                groupedUsers(game,original:original,numbers:numbers,row:row)
            }
        }
    }

    private func sendSelected(confirmOriginalAccount:Bool=false) {
        guard readyDestination,(!restoringOriginals || confirmOriginalAccount) else{return}
        model.startUpload(selected,destinationTitle:normalizedDestination,allowTitleOverride:confirmedOverride,confirmOriginalAccount:confirmOriginalAccount)
    }

    var body:some View {
        NavigationStack {
            List {
                Group {
                Section {
                    Label(model.uploadConsolePaired ? "Pairing approval saved" : "Pairing required",systemImage:model.uploadConsolePaired ? "checkmark.circle.fill" : "exclamationmark.circle")
                        .foregroundStyle(model.uploadConsolePaired ? Color.green : Color.secondary)
                        .garlicFont(.subheadline)
                }
                Section("Ready results") {
                    if candidates.isEmpty {Text("Encrypt or resign a save first.")}
                    Text("\(selected.count) of \(candidateIDs.count) saves selected").garlicFont(.caption).foregroundStyle(.secondary)
                    groupedSaves(processedGroups,original:false) {item in
                        VStack(alignment:.leading,spacing:5) {
                            Toggle(item.filename,isOn:Binding(get:{selected.contains(item.id)},set:{changeSelection([item.id],select:$0,original:false)})).disabled(model.busy)
                            if let region=detectedTitles[item.id] ?? item.targetTitleID {Text("Destination: \(region)").garlicFont(.caption)}
                            if let url=model.resultURL(item) {ShareLink(item:url){Label("Export ZIP",systemImage:"square.and.arrow.up")}}
                        }
                    }
                }
                Section("Downloaded PS5 Originals") {
                    groupedSaves(originalGroups,original:true) {file in
                        Toggle(file.name,isOn:Binding(get:{selected.contains(file.id)},set:{changeSelection([file.id],select:$0,original:true)})).disabled(model.busy)
                    }
                }
                Section("Destination") {
                    DestinationTitleField(model:model,title:editableDestination).disabled(restoringOriginals || model.busy)
                    if !selected.isEmpty && !selectionInspected {
                        ProgressView()
                    } else if knownTitles.count>1 {
                        Text("Select saves for one game at a time.").garlicFont(.caption).foregroundStyle(.orange)
                    } else if let automaticTitle {
                        if !manualDestination {
                            Label("Automatically detected",systemImage:"checkmark.circle.fill").garlicFont(.caption).foregroundStyle(.green)
                        } else {
                            Button("Use detected title ID") {
                                destinationTitle=automaticTitle;manualDestination=false;confirmedOverride=false
                            }.disabled(model.busy)
                        }
                    } else if !selected.isEmpty {
                        Text("Some save title IDs could not be detected. Enter the destination manually.").garlicFont(.caption).foregroundStyle(.secondary)
                    }
                    if overrideMismatch {
                        Text("The destination differs from the detected title. This changes the transfer location, not the save metadata.").garlicFont(.caption).foregroundStyle(.orange)
                        Toggle("Confirm manual destination",isOn:$confirmedOverride).disabled(model.busy)
                    }
                }
                Section("Transfer to PS5") {
                    LabeledContent("Transfer Oracle",value:model.useLocalTransferOracle ? "Local JB Worker" : "GarlicSaves")
                    if !model.uploading {
                        if readyDestination {
                            Label("Ready to transfer",systemImage:"checkmark.circle.fill").foregroundStyle(.green)
                        } else {
                            if !selectionInspected && !selected.isEmpty {
                                ProgressView()
                            }
                            ForEach(readinessReasons,id:\.self){reason in
                                Label(model.displayStatus(reason,privateMode:privacyMode),systemImage:"exclamationmark.circle").garlicFont(.caption).foregroundStyle(.secondary)
                            }
                        }
                    }
                    Text("PS5 Data Transfer may skip existing saves. Verify the destination and account, and keep original backups.").garlicFont(.caption).foregroundStyle(.secondary)
                    if restoringOriginals {
                        Text("Original saves are restored unchanged. For a different account or region, resign or convert first.").garlicFont(.caption).foregroundStyle(.secondary)
                    }
                    Button("Start transfer to PS5"){
                        if restoringOriginals {confirmOriginalRestore=true}
                        else if model.existingUploadTitles(selected,destinationTitle:normalizedDestination).isEmpty {
                            sendSelected()
                        } else {confirmExisting=true}
                    }
                        .disabled(!readyDestination)
                    if !model.uploading {
                        Text(model.displayStatus(model.uploadStatus,privateMode:privacyMode)).garlicFont(.caption).textSelection(.enabled)
                        DisclosureGroup("Report PS5 error") {
                            PrivacyTextField("PS5 error code (optional)",text:$ps5Error).textInputAutocapitalization(.characters).autocorrectionDisabled()
                            Button("Add error to log"){model.noteUploadConsoleError(ps5Error);ps5Error=""}.disabled(ps5Error.trimmingCharacters(in:.whitespacesAndNewlines).isEmpty)
                        }
                    }
                }

                }.listRowBackground(palette.card)
            }.garlicListBackground(palette.background)
            .confirmationDialog("Existing saves detected",isPresented:$confirmExisting,titleVisibility:.visible) {
                Button("Send anyway"){sendSelected()}
                Button("Cancel",role:.cancel){}
            } message:{
                Text("The last PS5 save list includes this game for the target account. Data Transfer may skip it. Back up the existing save and remove it on the PS5 only if you intend to replace it. The list may be outdated.")
            }
            .confirmationDialog("Confirm original PS5 account and console",isPresented:$confirmOriginalRestore,titleVisibility:.visible) {
                Button("Send anyway"){sendSelected(confirmOriginalAccount:true)}
                Button("Cancel",role:.cancel){}
            } message:{
                Text("Original saves are restored unchanged. For a different account or region, resign or convert first.") + Text("\n\n") + Text("PS5 Data Transfer may skip existing saves. Verify the destination and account, and keep original backups.")
            }
            .navigationTitle("Upload Saves")
            .toolbar{ToolbarItem(placement:.cancellationAction){Button("Close"){dismiss()}.disabled(model.uploading)}}
            .interactiveDismissDisabled(model.uploading)
            .safeAreaInset(edge:.bottom,spacing:0) {
                if model.uploading || !model.uploadLogs.isEmpty {
                    CompactUploadLog(model:model)
                }
            }
        }
        // The review session belongs to the entire navigation stack, not
        // its root list. Pushing the game picker must not reset the draft
        // or re-enable automatic PS5 discovery.
        .onAppear {
            model.setUploadReviewActive(true)
            if !initializedSelection {
                selected=model.lastUploadSelection.intersection(candidateIDs)
                initializedSelection=true
            }
        }
        .onDisappear {model.setUploadReviewActive(false)}
        .onChange(of:candidateIDs) {_,ids in selected.formIntersection(ids)}
        .onChange(of:selected) {_,_ in
            manualDestination=false;confirmedOverride=false;destinationTitle=""
        }
        .task(id:selected) {
            let selection=selected
            detectedTitles=[:];inspectedSelection=[]
            guard !selection.isEmpty,!restoringOriginals else{return}
            let titles=await model.detectedUploadTitles(selection)
            guard !Task.isCancelled,selected==selection else{return}
            detectedTitles=titles;inspectedSelection=selection
        }
    }
}

@MainActor private struct CompactUploadLog:View {
    @Environment(\.garlicScreenPalette) private var palette
    @AppStorage("privacyMode") private var privacyMode=false
    @ObservedObject var model:Model
    private var recent:[ReportLine] {Array(model.uploadLogs.suffix(40))}
    // Display-only milestone tracking. Never use log messages to release the
    // protocol gate, retry a request, or alter transfer readiness.
    private var waitingAfterPower:Date? {
        guard model.uploading,!model.uploadNeedsPower,
              let released=model.uploadLogs.lastIndex(where:{$0.message == "[Command] Source power confirmation released."}) else{return nil}
        let subsequent=model.uploadLogs.suffix(from:released+1)
        guard subsequent.contains(where:{$0.message == "Paired console authorized. Waiting for save requests."}),
              !subsequent.contains(where:{$0.message.hasPrefix("[Data] Sending file record") || $0.message.hasPrefix("All prepared images") || $0.message.hasPrefix("Transfer complete") || $0.message.contains("ERROR:")}) else{return nil}
        return model.uploadLogs[released].date
    }
    var body:some View {
        VStack(alignment:.leading,spacing:6) {
            HStack(spacing:8) {
                if model.uploading {ProgressView().controlSize(.small)}
                Label(model.uploading ? "Transfer in progress" : "Upload log",systemImage:"terminal")
                    .garlicFont(.caption,weight:.semibold)
                Spacer()
                ShareLink(item:model.privateReport(model.uploadReport,enabled:privacyMode)){Image(systemName:"square.and.arrow.up").garlicFont(.subheadline)}
                    .accessibilityLabel("Share full upload log")
            }
            if let since=waitingAfterPower {
                VStack(alignment:.leading,spacing:4) {
                    HStack(alignment:.firstTextBaseline,spacing:8) {
                        Label("Power confirmation completed",systemImage:"checkmark.circle.fill")
                            .garlicFont(.caption,weight:.semibold).foregroundStyle(.green)
                        Spacer(minLength:4)
                        Text(since,style:.timer)
                            .garlicFont(.caption,weight:.medium).monospacedDigit()
                            .foregroundStyle(.secondary)
                    }
                    Text("Waiting for PS5 to continue").garlicFont(.subheadline,weight:.medium)
                    Text("The PS5 screen may take time to change. No additional power confirmation is needed.")
                        .garlicFont(.caption).foregroundStyle(.secondary)
                        .fixedSize(horizontal:false,vertical:true)
                }.frame(maxWidth:.infinity,alignment:.leading)
            }
            ScrollViewReader {proxy in
                ScrollView {
                    LazyVStack(alignment:.leading,spacing:4) {
                        if recent.isEmpty {Text(model.displayStatus(model.uploadStatus,privateMode:privacyMode)).garlicFont(.caption2)}
                        ForEach(recent){line in
                            Text(model.displayStatus(line.message,privateMode:privacyMode)).font(.system(.caption2,design:.monospaced))
                                .foregroundStyle(line.message.contains("ERROR") ? Color.red : Color.primary)
                                .textSelection(.enabled).frame(maxWidth:.infinity,alignment:.leading)
                        }
                        Color.clear.frame(height:1).id("compact-upload-end")
                    }.padding(6)
                }
                .frame(height:82)
                .background(.quaternary.opacity(0.5),in:RoundedRectangle(cornerRadius:8))
                .onAppear{proxy.scrollTo("compact-upload-end",anchor:.bottom)}
                .onChange(of:model.uploadLogs.last?.id){_,_ in proxy.scrollTo("compact-upload-end",anchor:.bottom)}
            }
            if model.uploading {
                HStack {
                    Button("Continue"){model.confirmUploadPower()}
                        .buttonStyle(.borderedProminent).tint(palette.button ?? Color.accentColor)
                        .disabled(!model.uploadNeedsPower)
                        .accessibilityHint("Manual fallback for automatic source power confirmation")
                    Spacer()
                    Button("Stop transfer",role:.destructive){model.cancel()}.buttonStyle(.bordered)
                }.garlicFont(.caption)
            }
        }
        .padding(.horizontal,16).padding(.vertical,8)
        .frame(maxWidth:.infinity,alignment:.leading)
        .background { if let card=palette.card {card} else {Rectangle().fill(.regularMaterial)} }
    }
}
