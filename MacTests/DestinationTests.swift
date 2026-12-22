import Foundation
import Testing
@testable import Mosaic

@MainActor
@Test func nestedDestination() async throws {
    let fm = FileManager.default
    let source = fm.temporaryDirectory.appendingPathComponent(UUID().uuidString).resolvingSymlinksInPath()
    let output = source.appendingPathComponent("DNGs")
    let original = source.appendingPathComponent("Photos/test.NEF")
    let existing = output.appendingPathComponent("Photos/test.dng")
    try fm.createDirectory(at: original.deletingLastPathComponent(), withIntermediateDirectories: true)
    defer { try? fm.removeItem(at: source) }
    let state = Session()
    state.source = source
    let frame = Frame(source: original, relative: "Photos/test.NEF", star: true)
    state.scanned = [frame, Frame(source: output.appendingPathComponent("other.NEF"), relative: "DNGs/other.NEF", star: true)]
    state.setDestination(output)
    #expect(state.canConvert)
    #expect(state.frames.count == 1)
    #expect(!fm.fileExists(atPath: output.path))
    try fm.createDirectory(at: existing.deletingLastPathComponent(), withIntermediateDirectories: true)
    try Data([123]).write(to: existing)
    let wrote = try await Bridge.convert(frame, to: output)
    #expect(!wrote)
    #expect(try Data(contentsOf: existing) == Data([123]))
    state.setDestination(source)
    #expect(!state.canConvert)
    state.setDestination(source.deletingLastPathComponent())
    #expect(!state.canConvert)
    state.setDestination(output)
    #expect(state.canConvert)
}
