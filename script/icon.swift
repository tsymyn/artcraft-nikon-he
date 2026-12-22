import AppKit
let folder = URL(fileURLWithPath: CommandLine.arguments[1])
for base in [16,32,128,256,512] {
    for scale in [1,2] {
        let size = base * scale
        let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size,
            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
            colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)!
        let context = NSGraphicsContext.current!.cgContext
        context.scaleBy(x: CGFloat(size)/1024, y: CGFloat(size)/1024)
        let tile = NSBezierPath(roundedRect: CGRect(x: 98,y: 98,width: 828,height: 828), xRadius: 185,yRadius: 185)
        NSGradient(colors: [.systemTeal, .systemBlue, .systemIndigo])!.draw(in: tile,angle: 130)
        context.translateBy(x: 512,y: 512)
        for _ in 0..<6 {
            let blade = NSBezierPath()
            blade.move(to: NSPoint(x: -145,y: 237))
            blade.line(to: NSPoint(x: 116,y: 237))
            blade.line(to: NSPoint(x: 45,y: 114))
            blade.line(to: NSPoint(x: -216,y: 114))
            blade.close()
            NSColor.white.setFill()
            blade.fill()
            context.rotate(by: -.pi/3)
        }
        NSGraphicsContext.restoreGraphicsState()
        let name = "icon_\(base)x\(base)" + (scale == 1 ? "" : "@2x") + ".png"
        try rep.representation(using: .png, properties: [:])!.write(to: folder.appendingPathComponent(name))
    }
}
