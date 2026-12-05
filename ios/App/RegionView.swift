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
                    }
                    if !sourceError.isEmpty {Text(LocalizedStringKey(privacyMode ? "Hidden in Privacy mode" : sourceError)).garlicFont(.caption).foregroundStyle(.orange)}
                }
                Section("Destination region") {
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
    private var candidateIDs:Set<UUID> {Set(candidates.map(\.id))}
    @State private var ps5Error=""
    @State private var destinationTitle=""
    @State private var confirmExisting=false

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
                    Button(selected==candidateIDs ? "Deselect all" : "Select all") {
                        selected=selected==candidateIDs ? [] : candidateIDs
                    }.disabled(model.busy || candidates.isEmpty)
                    if !selected.isEmpty {
                        Text("\(selected.count) of \(candidates.count) saves selected").garlicFont(.caption).foregroundStyle(.secondary)
                    }
                    ForEach(candidates) {item in
                        VStack(alignment:.leading,spacing:5) {
                            Toggle(item.filename,isOn:Binding(get:{selected.contains(item.id)},set:{if $0 {selected.insert(item.id)} else {selected.remove(item.id)}})).disabled(model.busy)
                            if let region=item.targetTitleID {Text("Destination: \(region)").garlicFont(.caption)}
                            if let url=model.resultURL(item) {ShareLink(item:url){Label("Export ZIP",systemImage:"square.and.arrow.up")}}
                        }
                    }
                }
                Section("Destination") {
                    DestinationTitleField(model:model,title:$destinationTitle)
                }
                Section("Transfer to PS5") {
                    if !model.uploading {
                        if model.canStartUpload(selected) {
                            Label("Ready to transfer",systemImage:"checkmark.circle.fill").foregroundStyle(.green)
                        } else {
                            ForEach(model.uploadBlockers(selected),id:\.self){reason in
                                Label(model.displayStatus(reason,privateMode:privacyMode),systemImage:"exclamationmark.circle").garlicFont(.caption).foregroundStyle(.secondary)
                            }
                        }
                    }
                    Text("PS5 Data Transfer may skip existing saves. Verify the destination and account, and keep original backups.").garlicFont(.caption).foregroundStyle(.secondary)
                    Button("Start transfer to PS5"){
                        if model.existingUploadTitles(selected,destinationTitle:destinationTitle).isEmpty {
                            model.startUpload(selected,destinationTitle:destinationTitle)
                        } else {confirmExisting=true}
                    }
                        .disabled(!model.canStartUpload(selected) || (!destinationTitle.trimmingCharacters(in:.whitespacesAndNewlines).isEmpty && !SaveOwner.validTitle(destinationTitle.trimmingCharacters(in:.whitespacesAndNewlines).uppercased())))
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
                Button("Send anyway"){model.startUpload(selected,destinationTitle:destinationTitle)}
                Button("Cancel",role:.cancel){}
            } message:{
                Text("The last PS5 save list includes this game for the target account. Data Transfer may skip it. Back up the existing save and remove it on the PS5 only if you intend to replace it. The list may be outdated.")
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
    }
}

@MainActor private struct CompactUploadLog:View {
    @Environment(\.garlicScreenPalette) private var palette
    @AppStorage("privacyMode") private var privacyMode=false
    @ObservedObject var model:Model
    private var recent:[ReportLine] {Array(model.uploadLogs.suffix(40))}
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
