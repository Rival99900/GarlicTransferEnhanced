import SwiftUI
import GarlicCore

/// The cloud backups of GarlicSaves (GarlicTransfer Enhanced 0.7.0): list,
/// send a downloaded save, put a backup back in the app, save it, delete it.
struct CloudBackupsView:View {
    @ObservedObject var model:Model
    @AppStorage("privacyMode") private var privacyMode=false
    @State private var cloud=CloudState.loading
    @State private var work:Task<Void,Never>?
    @State private var progress:Double?
    @State private var message:String?
    @State private var deleting:CloudBackup?
    @State private var saving:URL?
    @State private var choosingPlace=false

    /// The newest copy of each save of one game and one account.
    private struct Game:Identifiable {
        let title:String
        let account:String
        let owner:String
        var files:[String:DownloadedFile]
        var id:String {title+account}
        var size:UInt64 {files.values.reduce(0){$0+$1.size}}
    }
    private var games:[Game] {
        var found:[String:Game]=[:]
        for file in model.downloadedFiles {
            guard let account=file.sourceAccountID?.lowercased(),CloudBundle.owner(ofWorkerAccount:account) != nil,CloudBundle.validTitle(file.title) else{continue}
            var game=found[file.title+account] ?? Game(title:file.title,account:account,owner:file.displayOwner,files:[:])
            let known=game.files[file.name]?.downloadedAt ?? .distantPast
            if game.files[file.name]==nil || (file.downloadedAt ?? .distantPast)>known {game.files[file.name]=file}
            found[game.id]=game
        }
        return found.values.sorted{(GameTitles.name($0.title),$0.id)<(GameTitles.name($1.title),$1.id)}
    }
    private var backups:[(title:String,list:[CloudBackup])] {
        guard case .ready(_,_,let all)=cloud else{return []}
        let ready=all.filter(\.ready).sorted{$0.created>$1.created}
        var order:[String]=[],groups:[String:[CloudBackup]]=[:]
        for backup in ready {
            if groups[backup.title]==nil {order.append(backup.title)}
            groups[backup.title,default:[]].append(backup)
        }
        return order.map{($0,groups[$0] ?? [])}
    }
    private var isMember:Bool {if case .ready(true,_,_)=cloud {return true};return false}
    private func gameName(_ title:String)->String? {
        let name=GameTitles.name(title)
        return name=="Unknown game" ? nil : name
    }
    private func label(_ title:String)->String {
        title.isEmpty ? model.localized("Other files") : (gameName(title).map{$0+" - "} ?? "")+title
    }
    private func size(_ bytes:Int64)->String {ByteCountFormatter.string(fromByteCount:bytes,countStyle:.file)}
    private func date(_ text:String)->String {
        let precise=ISO8601DateFormatter()
        precise.formatOptions=[.withInternetDateTime,.withFractionalSeconds]
        guard let date=ISO8601DateFormatter().date(from:text) ?? precise.date(from:text) else{return ""}
        return date.formatted(date:.abbreviated,time:.shortened)
    }

    var body:some View {
        List {
            Section {
                status
                if work != nil {
                    if let progress {ProgressView(value:progress)} else {ProgressView()}
                    Button("Cancel",role:.cancel){work?.cancel()}
                }
                if let message {Text(model.localized(message)).garlicFont(.caption).foregroundStyle(.secondary).textSelection(.enabled)}
            }
            if isMember && !games.isEmpty {
                Section("Downloaded saves") {
                    ForEach(games){game in
                        VStack(alignment:.leading,spacing:6) {
                            Text(label(game.title)).garlicFont(.headline)
                            Text((privacyMode ? "" : game.owner+" · ")+size(Int64(game.size))).garlicFont(.caption).foregroundStyle(.secondary)
                            Button {upload(game)} label:{Label("Upload to cloud",systemImage:"icloud.and.arrow.up")}.buttonStyle(.borderless).disabled(work != nil)
                        }
                    }
                }
            }
            ForEach(backups,id:\.title){group in
                Section(label(group.title)) {
                    ForEach(group.list){backup in
                        VStack(alignment:.leading,spacing:8) {
                            Text([date(backup.created),size(backup.size)].filter{!$0.isEmpty}.joined(separator:" · ")).garlicFont(.subheadline)
                            if group.title.isEmpty {Text(backup.name).garlicFont(.caption).foregroundStyle(.secondary)}
                            HStack(spacing:18) {
                                if backup.restorable {Button("Restore"){restore(backup)}.disabled(work != nil || !model.canManageSaves)}
                                Button("Save as a file"){save(backup)}.disabled(work != nil)
                                Spacer()
                                Button(role:.destructive){deleting=backup} label:{Image(systemName:"trash").accessibilityLabel("Delete")}.disabled(work != nil)
                            }.buttonStyle(.borderless)
                        }
                    }
                }
            }
        }
        .navigationTitle("Cloud backups")
        .toolbar {ToolbarItem(placement:.primaryAction){Button {Task{await load()}} label:{Image(systemName:"arrow.clockwise").accessibilityLabel("Refresh")}.disabled(work != nil)}}
        .refreshable {await load()}
        .task {await load()}
        .fileMover(isPresented:$choosingPlace,file:saving){_ in saving=nil}
        .confirmationDialog("This backup is removed from GarlicSaves for good.",isPresented:Binding(get:{deleting != nil},set:{if !$0 {deleting=nil}}),titleVisibility:.visible,presenting:deleting){backup in
            Button("Delete",role:.destructive){run(done:"Cloud backup deleted."){client,_ in try await client.delete(backup.id)}}
            Button("Cancel",role:.cancel){deleting=nil}
        }
    }

    @ViewBuilder private var status:some View {
        switch cloud {
        case .loading:Text("Checking your cloud space…")
        case .signedOut:reason("Sign in to GarlicSaves to keep your saves online. The cloud comes with the monthly plan that renews, and with the 65-day, 4-month and 1-year plans.",signIn:true)
        case .otherServer:reason("Cloud backups only work with garlicsaves.com. Another server is set in Settings.")
        case .missing:reason("GarlicSaves has no cloud space for this account yet. If you just became a member, wait a moment and press Refresh.",plans:true)
        case .refused(let detail):reason("GarlicSaves refused the key of this installation. Authorize it again.",detail:detail,signIn:true)
        case .failed(let detail):reason("GarlicSaves did not answer. Check your connection, then press Refresh.",detail:detail)
        case .ready(let member,let used,_):
            if !member {reason("25 GB to keep your encrypted saves online, even without PlayStation Plus. The cloud comes with the monthly plan that renews, and with the 65-day, 4-month and 1-year plans.",plans:true)}
            if member || used>0 {
                VStack(alignment:.leading,spacing:6) {
                    Text(verbatim:size(used)+" / 25 GB")
                    ProgressView(value:min(1,Double(used)/Double(CloudBundle.limit)))
                }
            }
        }
    }
    @ViewBuilder private func reason(_ text:String,detail:String="",signIn:Bool=false,plans:Bool=false)->some View {
        Text(model.localized(text)).garlicFont(.subheadline).foregroundStyle(.secondary)
        if !detail.isEmpty {Text(detail).garlicFont(.caption).foregroundStyle(.secondary).textSelection(.enabled)}
        if signIn {Button("Authorize this installation"){model.authorize()}.disabled(model.busy)}
        if plans {Link("See the plans",destination:URL(string:"https://garlicsaves.com/plans/priority")!)}
    }

    private func load()async {
        cloud=await CloudClient.state(origin:model.workerOrigin,credentials:model.credentials)
    }
    private func run(done:String?,_ action:@escaping @MainActor (CloudClient,URL)async throws->Void) {
        guard work==nil else{return}
        guard let client=CloudClient(origin:model.workerOrigin,credentials:model.credentials) else{Task{await load()};return}
        message=nil;progress=nil;deleting=nil
        work=Task { @MainActor in
            let manager=FileManager.default
            let folder=manager.temporaryDirectory.appendingPathComponent("Cloud",isDirectory:true)
            do {
                // What a restore or a file left here before is no longer needed.
                try? manager.removeItem(at:folder)
                try manager.createDirectory(at:folder,withIntermediateDirectories:true)
                try await action(client,folder)
                message=done
            } catch is CancellationError {message=nil}
            catch {message=error.localizedDescription}
            await load()
            work=nil;progress=nil
        }
    }
    private func upload(_ game:Game) {
        let files=game.files.values.sorted{$0.name<$1.name}.map{(name:$0.name,url:model.downloadedURL($0))}
        run(done:"Uploaded to My Backups on GarlicSaves."){client,folder in
            let bundle=folder.appendingPathComponent("upload.gsbackup")
            let account=game.account,title=game.title
            try await Task.detached(priority:.utility){try CloudBundle.pack(account:account,title:title,files:files,to:bundle)}.value
            progress=0
            try await client.upload(bundle,name:CloudBundle.backupName(title:title,game:gameName(title)),title:title){value in await MainActor.run{progress=value}}
            try? FileManager.default.removeItem(at:bundle)
        }
    }
    /// The saves come back as encrypted imports, ready for “Upload to PS5”.
    private func restore(_ backup:CloudBackup) {
        let accounts=Array(Set(model.downloadedFiles.compactMap{$0.sourceAccountID?.lowercased()}+model.psnAccounts.accounts.map{$0.accountID.lowercased()}))
        run(done:"Cloud backup restored."){client,folder in
            let bundle=folder.appendingPathComponent("download.gsbackup"),saves=folder.appendingPathComponent("Saves",isDirectory:true)
            try await client.download(backup,to:bundle)
            try FileManager.default.createDirectory(at:saves,withIntermediateDirectories:true)
            let found=try await Task.detached(priority:.utility){try CloudBundle.unpack(bundle,accounts:accounts,title:backup.title,into:saves)}.value
            try? FileManager.default.removeItem(at:bundle)
            // One transfer at a time: the import starts after the current one, and reads this folder until its end.
            while !model.canManageSaves {try await Task.sleep(nanoseconds:200_000_000)}
            model.importUploadImages(found.files,account:found.account)
            while !model.canManageSaves {try await Task.sleep(nanoseconds:200_000_000)}
        }
    }
    private func save(_ backup:CloudBackup) {
        run(done:nil){client,folder in
            let file=folder.appendingPathComponent(CloudBundle.safeName(backup.name) ? backup.name : backup.id)
            try await client.download(backup,to:file)
            saving=file;choosingPlace=true
        }
    }
}
