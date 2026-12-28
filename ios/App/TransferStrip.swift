import GarlicCore
import SwiftUI

/// GarlicTransfer Enhanced 0.7.0: where a transfer is, as at the top of the
/// window on a computer: a ring, the road of its steps and a bar.
struct TransferStrip:View {
    let title:String
    let symbol:String
    let steps:[String]
    let stage:TransferStage
    let detail:String
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var moving=false
    private var color:Color {stage.mood == .attention ? .orange : .green}
    private var share:Double? {stage.mood == .done ? 1 : stage.share}

    var body:some View {
        VStack(alignment:.leading,spacing:10) {
            HStack(spacing:12) {
                ring
                VStack(alignment:.leading,spacing:2) {
                    Text(LocalizedStringKey(title)).garlicFont(.subheadline,weight:.semibold)
                    if !detail.isEmpty {
                        Text(detail).garlicFont(.caption).foregroundStyle(.secondary).lineLimit(stage.mood == .attention ? nil : 3)
                    }
                }.frame(maxWidth:.infinity,alignment:.leading)
                if let share,stage.mood == .active {
                    Text(verbatim:"\(Int(share*100)) %").garlicFont(.title3,weight:.bold).monospacedDigit().foregroundStyle(color)
                }
            }
            bar
            HStack(alignment:.top,spacing:6) {
                ForEach(Array(steps.enumerated()),id:\.offset) {index,step in
                    let passed=index<stage.step || stage.mood == .done
                    let here=index==stage.step && !passed
                    VStack(spacing:4) {
                        Image(systemName:passed ? "checkmark.circle.fill" : "\(index+1).circle.fill")
                            .foregroundStyle(passed || here ? color : Color.secondary.opacity(0.45))
                        Text(LocalizedStringKey(step)).garlicFont(.caption2,weight:here ? .bold : .regular)
                            .foregroundStyle(here ? Color.primary : Color.secondary)
                            .multilineTextAlignment(.center).lineLimit(2).minimumScaleFactor(0.7)
                    }.frame(maxWidth:.infinity)
                }
            }
        }
        .padding(.horizontal,16).padding(.vertical,12)
        .background(.regularMaterial)
        .overlay(alignment:.bottom) {Divider()}
        .accessibilityElement(children:.combine)
        .onAppear {
            guard !reduceMotion else {return}
            withAnimation(.linear(duration:1.4).repeatForever(autoreverses:false)) {moving=true}
        }
    }
    private var ring:some View {
        ZStack {
            Circle().stroke(Color.secondary.opacity(0.2),lineWidth:4)
            if let share {
                Circle().trim(from:0,to:share).stroke(color,style:StrokeStyle(lineWidth:4,lineCap:.round)).rotationEffect(.degrees(-90))
            } else if stage.mood == .active {
                Circle().trim(from:0,to:0.25).stroke(color,style:StrokeStyle(lineWidth:4,lineCap:.round)).rotationEffect(.degrees(moving ? 360 : 0))
            }
            Image(systemName:stage.mood == .done ? "checkmark" : symbol).foregroundStyle(color)
        }.frame(width:44,height:44).accessibilityHidden(true)
    }
    private var bar:some View {
        GeometryReader {space in
            let wide=space.size.width*(share ?? (stage.mood == .active ? 1 : 0))
            ZStack(alignment:.leading) {
                Capsule().fill(Color.secondary.opacity(0.2))
                if share != nil {Capsule().fill(LinearGradient(colors:[color.opacity(0.65),color],startPoint:.leading,endPoint:.trailing)).frame(width:wide)}
                if stage.mood == .active && wide>0 && !reduceMotion {
                    Capsule().fill(LinearGradient(colors:[.clear,share == nil ? color : Color.white.opacity(0.5),.clear],startPoint:.leading,endPoint:.trailing))
                        .frame(width:wide*0.4).offset(x:moving ? wide : -wide*0.4).frame(width:wide,alignment:.leading).clipped()
                }
            }
        }.frame(height:8).clipShape(Capsule()).accessibilityHidden(true)
    }
}
