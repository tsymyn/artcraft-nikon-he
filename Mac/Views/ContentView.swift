import SwiftUI

struct ContentView: View {
    @State private var session = Session()

    var body: some View {
        VStack(alignment: .leading, spacing: 22) {
            HStack(spacing: 14) {
                Image(systemName: "camera.aperture")
                    .font(.system(size: 36, weight: .medium))
                    .foregroundStyle(.white)
                    .frame(width: 60, height: 60)
                    .background(LinearGradient(colors: [.indigo,.blue,.teal], startPoint: .topLeading, endPoint: .bottomTrailing),
                                in: RoundedRectangle(cornerRadius: 15))
                VStack(alignment: .leading, spacing: 3) {
                    Text("Mosaic").font(.system(size: 27, weight: .bold, design: .rounded))
                    Text("Nikon HE & HE★ to lossless DNG").foregroundStyle(.secondary)
                }
                Spacer()
                Label("Offline", systemImage: "lock.fill").font(.callout).foregroundStyle(.secondary)
            }
            VStack(spacing: 14) {
                folder("Originals", session.source, "folder", true)
                Divider()
                folder("DNG output", session.destination, "folder.badge.plus", false)
            }
            .padding(16)
            .background(.background, in: RoundedRectangle(cornerRadius: 14))
            .overlay(RoundedRectangle(cornerRadius: 14).stroke(.quaternary))
            HStack {
                counter("HE", session.frames.count - session.star)
                Divider()
                counter("HE★", session.star)
                Divider()
                counter("Other or unreadable", session.skipped)
            }.frame(height: 58)
            VStack(alignment: .leading, spacing: 7) {
                HStack {
                    Text(session.status).fontWeight(.medium).lineLimit(2)
                    Spacer()
                    if !session.warnings.isEmpty {
                        Button("Details") { session.showWarnings = true }.buttonStyle(.link)
                    }
                }
                ProgressView(value: session.progress)
                Text(session.detail.isEmpty ? "Originals stay untouched. Existing DNGs are skipped." : session.detail)
                    .font(.callout).foregroundStyle(.secondary).lineLimit(1).truncationMode(.middle)
            }
            Divider()
            HStack {
                Button("Show Output", systemImage: "folder") {
                    if let folder = session.destination { NSWorkspace.shared.open(folder) }
                }.disabled(session.destination.map { !FileManager.default.fileExists(atPath: $0.path) } ?? true)
                Spacer()
                if session.busy {
                    Button(session.stopping ? "Stopping…" : "Stop After File") { session.stopping = true }
                        .disabled(session.stopping)
                } else {
                    Button("Try First File") { Task { await session.convert(one: true) } }
                        .disabled(!session.canConvert)
                    Button("Convert All") { Task { await session.convert(one: false) } }
                        .buttonStyle(.borderedProminent).disabled(!session.canConvert)
                }
            }.controlSize(.large)
        }
        .padding(28)
        .frame(width: 600)
        .sheet(isPresented: $session.showWarnings) {
            VStack(alignment: .leading, spacing: 14) {
                Text("File details").font(.title2.bold())
                ScrollView { Text(session.warnings.joined(separator: "\n")).textSelection(.enabled) }
                HStack { Spacer(); Button("Done") { session.showWarnings = false }.keyboardShortcut(.defaultAction) }
            }.padding(22).frame(width: 510,height: 320)
        }
    }

    func counter(_ name: String, _ value: Int) -> some View {
        VStack(spacing: 3) {
            Text("\(value)").font(.system(size: 25, weight: .semibold, design: .rounded)).monospacedDigit()
            Text(name).font(.callout).foregroundStyle(.secondary)
        }.frame(maxWidth: .infinity)
    }

    func folder(_ name: String, _ url: URL?, _ symbol: String, _ original: Bool) -> some View {
        HStack(spacing: 12) {
            Image(systemName: symbol).font(.title2).foregroundStyle(.blue).frame(width: 28)
            VStack(alignment: .leading, spacing: 4) {
                Text(name).fontWeight(.semibold)
                Text(url?.path ?? (original ? "Folder of trusted NEF files" : "Subfolder or separate destination"))
                    .lineLimit(1).truncationMode(.middle).font(.callout).foregroundStyle(.secondary)
                    .help(url?.path ?? name)
            }
            Spacer()
            if !original, let source = session.source {
                Button("Use DNGs subfolder") {
                    session.setDestination(source.appendingPathComponent("DNGs", isDirectory: true))
                }.disabled(session.busy)
            }
            Button(url == nil ? "Choose…" : "Change…") { session.choose(original) }
                .disabled(session.busy).accessibilityLabel("Choose " + name)
        }
    }
}
