import SwiftUI
import UIKit
import Foundation
import GarlicCore

enum AppearanceMode:String,CaseIterable {
    case system="Default",light="Light",dark="Dark"
    var preferredScheme:ColorScheme? {
        switch self {
        case .system:return nil
        case .light:return .light
        case .dark:return .dark
        }
    }
}
enum MobileTheme:String,CaseIterable {
    case classic="Garlic Classic",spicy="Spicy Garlic",chill="Chill Onion",evil="Evil Onion",green="Green Onion",onion="Onion",neon="Neon Green"
    var scheme:ColorScheme { self == .onion ? .light : .dark }
    private var palette:(UInt32,UInt32,UInt32) {
        switch self {
        case .classic:return (0x0b0f14,0x161d27,0x4a90d9)
        case .spicy:return (0x0a1117,0x16242e,0xad5260)
        case .chill:return (0x101316,0x1b2328,0x64d2e0)
        case .evil:return (0x17101e,0x281b34,0xc28aff)
        case .green:return (0x101811,0x18291d,0x8ade72)
        case .onion:return (0xfafafa,0xf0f3f7,0x246ca8)
        case .neon:return (0x000000,0x101410,0x39ff14)
        }
    }
    private func color(_ hex:UInt32)->Color {Color(red:Double((hex>>16)&255)/255,green:Double((hex>>8)&255)/255,blue:Double(hex&255)/255)}
    var background:Color {color(palette.0)}
    var surface:Color {color(palette.1)}
    var accent:Color {color(palette.2)}
    // Keep the original palette in its native appearance, but use
    // contrast-appropriate surfaces when the user overrides light/dark.
    func background(for scheme:ColorScheme)->Color {
        if scheme==self.scheme {return background}
        return scheme == .light ? Color(uiColor:.systemGroupedBackground) : color(0x0b0f14)
    }
    func surface(for scheme:ColorScheme)->Color {
        if scheme==self.scheme {return surface}
        return scheme == .light ? Color(uiColor:.secondarySystemGroupedBackground) : color(0x161d27)
    }
}
struct ReportLine: Codable, Identifiable {
    var id=UUID()
    let date:Date
    let category:String
    let message:String
    var text:String {"\(date.ISO8601Format()) [\(category)] \(message)"}
    func localizedText(language:String)->String {
        let category=AppLocalization.message(self.category,language:language)
        let message=AppLocalization.message(self.message,language:language)
        return "\(date.ISO8601Format()) [\(category)] \(message)"
    }
    static func redact(_ input:String)->String {
        var value=String(input.prefix(1000))
        for pattern in [
            #"(?i)\b(?:[a-f0-9]{16,}|[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12})\b"#,
            #"\b(?:[0-9]{1,3}\.){3}[0-9]{1,3}\b"#,
            #"(?i)(?:worker[_ -]?key|job[_ -]?token|authorization|bearer)\s*[:=]\s*\S+"#,
            #"(?i)(?:/private/var/|/var/mobile/)[^\s]+"#
        ] {value=value.replacingOccurrences(of:pattern,with:"[redacted]",options:.regularExpression)}
        return value
    }
}
@MainActor struct ReportLogView:View {
    @AppStorage("privacyMode") private var privacyMode=false
    @ObservedObject var model:Model
    var uploadsOnly=false
    @State private var confirmClear=false
    private var entries:[ReportLine] {uploadsOnly ? model.uploadHistory : model.logs}
    var body:some View {
        ScrollViewReader {proxy in
            ScrollView {
                LazyVStack(alignment:.leading,spacing:8) {
                    if entries.isEmpty {Text(model.localized(uploadsOnly ? "No cached upload logs." : "No log entries yet."))}
                    ForEach(entries) {line in
                        Text(model.privateReport(line.localizedText(language:model.uiLanguage),enabled:privacyMode)).font(.system(.caption,design:.monospaced)).textSelection(.enabled).frame(maxWidth:.infinity,alignment:.leading)
                    }
                    Color.clear.frame(height:1).id("end")
                }.padding()
            }.onAppear{proxy.scrollTo("end",anchor:.bottom)}
            .onChange(of:entries.last?.id){_,_ in proxy.scrollTo("end",anchor:.bottom)}
        }
        .navigationTitle(model.localized(uploadsOnly ? "Upload History" : "Activity log"))
        .toolbar {
            ToolbarItemGroup(placement:.topBarTrailing) {
                ShareLink(item:model.privateReport(uploadsOnly ? model.uploadHistoryReport : model.reportText,enabled:privacyMode)) {Image(systemName:"square.and.arrow.up")}
                Button("Clear"){confirmClear=true}.disabled(uploadsOnly && !model.canClearCache)
            }
        }
        .safeAreaInset(edge:.bottom) {
            Text("Review logs before sharing. Keys and common identifiers are redacted, error messages may contain other personal details.").garlicFont(.caption).padding().frame(maxWidth:.infinity).background(.regularMaterial)
        }
        .confirmationDialog("Clear diagnostic history?",isPresented:$confirmClear) {
            Button("Clear log",role:.destructive){if uploadsOnly {model.clearUploadHistory()} else {model.clearLogs()}}
        }
    }
}
@MainActor struct ExperimentalView:View {
    @Environment(\.garlicScreenPalette) private var palette
    @Environment(\.scenePhase) private var scenePhase
    @AppStorage("privacyMode") private var privacyMode=false
    @ObservedObject var model:Model
    @ObservedObject var updates:UpdateMonitor
    @State private var confirmCache=false
    @State private var confirmMetadataReset=false
    var body:some View {
        List {
            Group {
            if updates.developerAccessGranted {
                Section {
                    HStack(spacing:8) {
                        Text("Developer mode")
                        Spacer(minLength:8)
                        HStack(spacing:5) {
                            Image(systemName:"lock.open.fill")
                            Text("Open")
                        }.foregroundStyle(.green).fixedSize(horizontal:true,vertical:true)
                    }.frame(minHeight:24).accessibilityElement(children:.combine)
                    Toggle("Decrypt to folder (Experimental)",isOn:Binding(get:{model.experimentalDecryptFolders},set:{model.setExperimentalDecryptFolders($0)}))
                        .disabled(model.busy || model.publishingFiles)
                    Text("Creates an extra standalone folder for each new decrypted save in Files → GarlicTransfer → Exports → Experimental Decrypted. Import a save folder under Encrypt to test it. Normal results are unchanged.").garlicFont(.caption).foregroundStyle(.secondary)
                    Toggle("Batch encryption (Experimental)",isOn:Binding(get:{model.experimentalBatchEncrypt},set:{model.setExperimentalBatchEncrypt($0)}))
                        .disabled(model.busy || model.useLocalWorker || model.workerOrigin != OnlineNetworkSettings.defaultOrigin)
                    Text("Attempts one server encryption job for up to eight compatible PS5 saves for the same game and target account. Worker API support is experimental. Incomplete results are rejected; originals and accepted jobs are retained.").garlicFont(.caption).foregroundStyle(.secondary)
                    Toggle("Preview supporter menu",isOn:Binding(get:{updates.supporterPreviewEnabled},set:{updates.setSupporterPreview($0)}))
                    if updates.supporterPreviewEnabled {
                        Picker("Preview plan",selection:$updates.supporterPreviewPlan) {
                            ForEach(SupporterPreviewPlan.allCases,id:\.self){plan in
                                Text(LocalizedStringKey(plan.rawValue)).tag(plan)
                            }
                        }
                        Stepper(value:$updates.supporterPreviewDays,in:0...30) {
                            LabeledContent("Days remaining",value:String(updates.supporterPreviewDays))
                        }
                        Text("Return to Settings to see the supporter preview. Sample data only, no actual priority access or billing changes.").garlicFont(.caption).foregroundStyle(.secondary)
                    }
                    Button {
                        Task {guard updates.developerAccessGranted else{return};await model.refreshAccountStatus(force:true)}
                    } label:{
                        HStack {
                            Label("Test supporter API",systemImage:"antenna.radiowaves.left.and.right")
                            if model.accountStatusLoading {Spacer();ProgressView()}
                        }
                    }.disabled(model.credentials==nil || model.accountStatusLoading)
                    if model.credentials==nil {
                        Text("Authorize GarlicSaves to test the live account API.").garlicFont(.caption).foregroundStyle(.secondary)
                    } else if model.accountStatusLoading {
                        Text("Checking account…").garlicFont(.caption).foregroundStyle(.secondary)
                    } else if let account=model.garlicSavesAccount {
                        Label("Account API responded",systemImage:"checkmark.circle").foregroundStyle(.green)
                            .garlicFont(.caption)
                        LabeledContent("Verified priority") {
                            Text(LocalizedStringKey(account.activePriority() ? "Active" : "Inactive"))
                        }.garlicFont(.caption)
                    } else if model.accountStatusUnavailable {
                        Label("Supporter status unavailable.",systemImage:"exclamationmark.circle")
                            .garlicFont(.caption).foregroundStyle(.orange)
                    }
                    if let date=model.supporterAPICheckedAt {
                        LabeledContent("Last checked") {Text(date,style:.relative)}.garlicFont(.caption).foregroundStyle(.secondary)
                    }
                } header:{Text("Developer tools")} footer:{
                    Text("The live API test reads the authorized account only. The preview does not change your real account or queue speed.")
                }
            }
            Section("Processing speed") {
                Picker("Mode",selection:Binding(get:{model.processingMode},set:{model.setProcessingMode($0)})) {
                    ForEach(QueueProcessingMode.allCases,id:\.self){mode in Text(LocalizedStringKey(mode.rawValue)).tag(mode)}
                }.pickerStyle(.segmented).disabled(model.busy || model.congestionLocksFast || model.useLocalWorker)
                if model.congestionLocksFast {
                    Label(LocalizedStringKey(model.loadAvailable ? "Server busy · Standard required" : "Server load unavailable · Standard required"),systemImage:"lock.fill")
                        .garlicFont(.caption).foregroundStyle(.orange)
                    Text("Fast mode returns when server load is normal. Verified priority accounts and verified developer tokens are exempt.").garlicFont(.caption).foregroundStyle(.secondary)
                }
                if !model.useLocalWorker && updates.developerAccessGranted {
                    if updates.canOverrideFast {
                        Label("Developer Fast override available",systemImage:"checkmark.shield").garlicFont(.caption).foregroundStyle(.green)
                    } else if updates.checkingReadAccess {
                        ProgressView("Verifying GitHub read access…").garlicFont(.caption)
                    } else {
                        Text("A verified GitHub read token is required for the developer override.").garlicFont(.caption).foregroundStyle(.secondary)
                    }
                }
                if model.manualProcessingMode != nil {
                    Button("Use account default"){model.resetProcessingMode()}.disabled(model.busy)
                }
                Text(model.localized("Account default")+": "+model.localized(model.accountDefaultProcessingMode.rawValue)+(model.hasVerifiedPriority ? " · "+model.localized("Priority account") : "")).garlicFont(.caption).foregroundStyle(.secondary)
                Text(model.localized(model.useLocalWorker ? "Local JB processing always runs one job at a time." : (model.processingMode == .fast ? "Rolling queue, up to two jobs with automatic server-error fallback." : "One job at a time."))).garlicFont(.caption).foregroundStyle(.secondary)
            }
            Section("Cache") {
                Button(role:.destructive){confirmCache=true} label:{Label("Clear Cache",systemImage:"trash")}
                    .disabled(!model.canClearCache)
                Text("Removes temporary transfer data and cached upload logs. Keeps saves, accounts, pairing and PS5 metadata, so no new browse is required.").garlicFont(.caption).foregroundStyle(.secondary)
                Button(role:.destructive){confirmMetadataReset=true} label:{Label("Reset PS5 Metadata",systemImage:"arrow.clockwise")}
                    .disabled(!model.canResetPS5Metadata)
                Text("For upload troubleshooting only. Removes the saved catalogue for the current or last selected PS5. Browse its save list once to restore it.").garlicFont(.caption).foregroundStyle(.secondary)
                if !model.cacheStatus.isEmpty {Text(model.localized(privacyMode ? "Hidden in Privacy mode" : model.cacheStatus)).garlicFont(.caption).foregroundStyle(.secondary)}
            }
            Section("Diagnostics") {
                NavigationLink("Upload History"){ReportLogView(model:model,uploadsOnly:true)}
                NavigationLink("Activity log"){ReportLogView(model:model)}
                Picker("Activity log retention",selection:Binding(get:{model.activityLogRetention},set:{model.setActivityLogRetention($0)})) {
                    ForEach(ActivityLogRetention.allCases,id:\.self){policy in
                        Text(LocalizedStringKey(policy.rawValue)).tag(policy)
                    }
                }
                Text("Automatically remove activity logs older than three hours, or keep them until manually cleared. Upload History and saves are unaffected.").garlicFont(.caption).foregroundStyle(.secondary)
            }
            }.listRowBackground(palette.card)
        }.garlicListBackground(palette.background).navigationTitle("Experimental")
        .task(id:scenePhase) {
            guard scenePhase == .active else{return}
            while !Task.isCancelled {
                await model.refreshAccountStatus()
                await model.refreshProcessingLoad()
                do {try await Task.sleep(for:.seconds(300))} catch {return}
            }
        }
        .confirmationDialog("Clear local cache?",isPresented:$confirmCache,titleVisibility:.visible) {
            Button("Clear Cache",role:.destructive){model.clearLocalCache()}
            Button("Cancel",role:.cancel){}
        } message: {
            Text("Temporary transfer data and cached upload logs are removed. Your saves, accounts, pairing, PS5 metadata and job history will be kept.")
        }
        .confirmationDialog("Reset PS5 metadata?",isPresented:$confirmMetadataReset,titleVisibility:.visible) {
            Button("Reset PS5 Metadata",role:.destructive){model.resetPS5Metadata()}
            Button("Cancel",role:.cancel){}
        } message: {
            Text("Your saves and pairing will be kept. You will need to browse the PS5 save list once before uploading again.")
        }
    }
}
