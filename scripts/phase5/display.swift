// swiftc -O -parse-as-library display.swift -o display
// Only record WindowServer timestamps and counts of changed pixels for the
// isolated synthetic test window. No desktop snapshots or audio are stored.
import Cocoa
import ScreenCaptureKit

final class FrameLog: NSObject, SCStreamOutput {
    var previous: [UInt32] = []
    var scale = mach_timebase_info_data_t()

    override init() {
        super.init()
        mach_timebase_info(&scale)
    }

    func stream(_ stream: SCStream, didOutputSampleBuffer sample: CMSampleBuffer,
                of type: SCStreamOutputType) {
        guard type == .screen, sample.isValid,
              let info = (CMSampleBufferGetSampleAttachmentsArray(sample,
                  createIfNecessary: false) as? [[SCStreamFrameInfo: Any]])?.first,
              let status = info[.status] as? Int, status == SCFrameStatus.complete.rawValue,
              let stamp = info[.displayTime] as? UInt64, stamp > 0,
              let pixel = sample.imageBuffer else { return }
        let now = mach_absolute_time()
        let diff = (Double(now) - Double(stamp)) * Double(scale.numer) / Double(scale.denom)
        let us = Int64((Date().timeIntervalSince1970 * 1e6 - diff / 1000).rounded())
        CVPixelBufferLockBaseAddress(pixel, .readOnly)
        defer { CVPixelBufferUnlockBaseAddress(pixel, .readOnly) }
        guard let base = CVPixelBufferGetBaseAddress(pixel) else { return }
        let width = CVPixelBufferGetWidth(pixel), height = CVPixelBufferGetHeight(pixel)
        let stride = CVPixelBufferGetBytesPerRow(pixel) / 4
        let data = base.assumingMemoryBound(to: UInt32.self)
        if previous.count != width * height {
            previous = Array(repeating: 0, count: width * height)
        }
        var changed = 0
        previous.withUnsafeMutableBufferPointer { pixels in
            for y in 0..<height {
                for x in 0..<width {
                    let p = data[y * stride + x]
                    if pixels[y * width + x] != p {
                        changed += 1
                        pixels[y * width + x] = p
                    }
                }
            }
        }
        print("\(us),\(changed)")
        fflush(stdout)
    }
}

@main
struct DisplayProbe {
    static func main() async throws {
        _ = NSApplication.shared
        let pid = pid_t(CommandLine.arguments[1])!
        let content = try await SCShareableContent.excludingDesktopWindows(
            true, onScreenWindowsOnly: true)
        guard let target = content.windows.filter({
            $0.owningApplication?.processID == pid && $0.windowLayer == 0
        }).max(by: { $0.frame.width < $1.frame.width }) else { exit(2) }
        let config = SCStreamConfiguration()
        config.width = Int(target.frame.width)
        config.height = Int(target.frame.height)
        config.showsCursor = false
        config.pixelFormat = kCVPixelFormatType_32BGRA
        config.minimumFrameInterval = CMTime(value: 1, timescale: 120)
        let stream = SCStream(filter: SCContentFilter(desktopIndependentWindow: target),
                              configuration: config, delegate: nil)
        let log = FrameLog()
        try stream.addStreamOutput(log, type: .screen, sampleHandlerQueue: DispatchQueue(label: "probe"))
        try await stream.startCapture()
        while kill(pid, 0) == 0 { try await Task.sleep(nanoseconds: 200_000_000) }
        try? await stream.stopCapture()
    }
}
