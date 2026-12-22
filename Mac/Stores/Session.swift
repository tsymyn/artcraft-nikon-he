import SwiftUI

@MainActor @Observable
final class Session {
    var source: URL?
    var destination: URL?
    var scanned: [Frame] = []
    var frames: [Frame] {
        guard let destination else { return scanned }
        return scanned.filter { !$0.source.pathComponents.starts(with: destination.pathComponents) }
    }
    var skipped = 0
    var status = "Choose a folder to scan its NEFs and subfolders."
    var detail = ""
    var busy = false
    var stopping = false
    var progress = 0.0
    var warnings = [String]()
    var showWarnings = false
    var star: Int { frames.filter(\.star).count }
    var canConvert: Bool { !busy && !frames.isEmpty && destination != nil }

    func choose(_ original: Bool) {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.canCreateDirectories = !original
        panel.prompt = original ? "Scan Folder" : "Use Folder"
        guard panel.runModal() == .OK, let url = panel.url?.resolvingSymlinksInPath() else { return }
        if original {
            source = url
            if let destination { setDestination(destination) }
            Task { await scan(url) }
        } else {
            setDestination(url)
        }
    }

    func setDestination(_ url: URL) {
        // An output subfolder is valid. Exclude its contents from the work list.
        let resolved = url.resolvingSymlinksInPath()
        if source?.pathComponents.starts(with: resolved.pathComponents) == true {
            destination = nil
            status = "Choose a subfolder or a separate folder for DNGs."
        } else {
            destination = resolved
            if !scanned.isEmpty {
                status = frames.isEmpty ? "All matching NEFs are inside the output folder." : "Ready to convert"
            }
        }
    }

    private func begin() {
        busy = true
        stopping = false
        progress = 0
        warnings = []
        detail = ""
    }

    func scan(_ root: URL) async {
        begin()
        scanned = []
        skipped = 0
        status = "Finding NEF files…"
        defer { busy = false; detail = "" }
        do {
            let files = try await Bridge.files(in: root)
            for (index, file) in files.enumerated() {
                if stopping { scanned = []; status = "Scan stopped"; return }
                status = "Scanning \(index + 1) of \(files.count)"
                detail = file.lastPathComponent
                let (ok, log) = try await Bridge.run(["--inspect", file.path])
                if ok {
                    let relative = file.pathComponents.dropFirst(root.pathComponents.count).joined(separator: "/")
                    scanned.append(Frame(source: file, relative: relative, star: log.contains("mode=14 ")))
                } else {
                    skipped += 1
                    warnings.append("\(file.lastPathComponent) — \(log.split(separator: "\n").last ?? "Unreadable")")
                }
                progress = Double(index+1) / Double(files.count)
            }
            status = frames.isEmpty ? "No supported HE files found" : "Found \(frames.count) supported NEFs"
        } catch {
            scanned = []
            status = error.localizedDescription
        }
    }

    func convert(one: Bool) async {
        guard let destination, canConvert else { return }
        begin()
        let items = frames.prefix(one ? 1 : frames.count)
        var written = 0
        var existing = 0
        for (index, frame) in items.enumerated() {
            if stopping { break }
            status = "Converting \(index+1) of \(items.count)"
            detail = frame.relative
            do {
                if try await Bridge.convert(frame, to: destination) { written += 1 }
                else { existing += 1 }
            } catch { warnings.append("\(frame.relative) — \(error.localizedDescription)") }
            progress = Double(index+1) / Double(items.count)
        }
        status = (stopping ? "Stopped · " : "") + "\(written) written · \(existing) existing · \(warnings.count) failed"
        detail = ""
        busy = false
    }
}
