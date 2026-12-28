import Foundation

/// GarlicTransfer Enhanced 0.7.0: where a transfer is, read from the messages
/// it already writes. Display only: nothing here can change a transfer.
public struct TransferStage:Equatable,Sendable {
    public enum Mood:Sendable {case active,attention,done}
    public let step:Int
    public let mood:Mood
    /// The part of the current save that is done, when the PS5 gave its size.
    public let share:Double?
    public init(step:Int,mood:Mood,share:Double?=nil) {
        self.step=step;self.mood=mood;self.share=share
    }

    public static let downloadSteps=["Power button","Save list","Saves"]
    public static let uploadSteps=["Preparing","PS5 menu","Sending","PS5 check"]

    /// `phase` is the one of the download window: connecting, select, receiving, finish or closing.
    public static func download(phase:String,message:String)->TransferStage {
        switch phase {
        case "select":return TransferStage(step:1,mood:.attention)
        case "receiving":return TransferStage(step:2,mood:.active,share:share(message,after:"Downloading "))
        case "finish":return TransferStage(step:2,mood:.done,share:1)
        case "closing":return TransferStage(step:2,mood:.done,share:1)
        default:return TransferStage(step:message.hasPrefix("Reading PS5 save catalogue") ? 1 : 0,mood:message.contains("power button") ? .attention : .active)
        }
    }

    /// The lines of the upload log, the oldest first. Another attempt starts over.
    public static func upload(_ messages:[String],needsPower:Bool=false)->TransferStage {
        var stage=TransferStage(step:0,mood:.active)
        let start=messages.lastIndex{$0.hasPrefix("--- New upload attempt")}.map{$0+1} ?? 0
        for message in messages.dropFirst(start) {
            if message.hasPrefix("Transfer complete") {stage=TransferStage(step:3,mood:.done,share:1)}
            else if message.hasPrefix("All prepared images") {stage=TransferStage(step:3,mood:.active)}
            else if message.hasPrefix("Sent "),let part=share(message,after:"Sent ") {stage=TransferStage(step:2,mood:.active,share:part)}
            else if message.hasPrefix("[Data] Sending file record"),stage.step<2 {stage=TransferStage(step:2,mood:.active)}
            else if message.hasPrefix("[Preflight] Prepared payload integrity verified"),stage.step<1 {stage=TransferStage(step:1,mood:.attention)}
        }
        return needsPower && stage.step<2 ? TransferStage(step:1,mood:.attention) : stage
    }

    /// "Downloading Game: 3.0 of 12.0 MiB · …" and "Sent 3 of 12 MiB — file".
    static func share(_ message:String,after start:String)->Double? {
        guard message.hasPrefix(start),let end=message.range(of:" MiB") else {return nil}
        let words=message[..<end.lowerBound].split(separator:" ")
        guard words.count>=3,words[words.count-2]=="of",let total=Double(words[words.count-1]),let done=Double(words[words.count-3]),total>0,done>=0 else {return nil}
        return min(1,done/total)
    }
}
