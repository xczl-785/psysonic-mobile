// App target only. A picker grants in-place access; the root bookmark never enters WebView.
import Foundation
import UIKit
import UniformTypeIdentifiers
import Darwin

@objc(PsysonicLocalLibrary)
final class PsysonicLocalLibrary: NSObject, UIDocumentPickerDelegate {
    private static let delegate = PsysonicLocalLibrary()
    private static let lock = NSLock()
    private static var scopes: [String: URL] = [:]
    private static let prefix = "psysonic-local-root."
    private static var choosing = false

    @objc static func choose() {
        guard !choosing else { return }
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        guard let window = scenes.filter({ $0.activationState == .foregroundActive }).flatMap({ $0.windows }).first(where: { $0.isKeyWindow }),
              var controller = window.rootViewController else {
            "".withCString { psysonic_local_root_selected($0) }; return
        }
        while let next = controller.presentedViewController { controller = next }
        choosing = true
        let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.folder], asCopy: false)
        picker.allowsMultipleSelection = false
        picker.delegate = delegate
        controller.present(picker, animated: true)
    }
    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) {
        Self.choosing = false
        "".withCString { psysonic_local_root_selected($0) }
    }
    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        Self.choosing = false
        var result = ""
        if let url = urls.first, url.startAccessingSecurityScopedResource() {
            defer { url.stopAccessingSecurityScopedResource() }
            // Apple's iOS directory bookmark recipe: persist bookmark data, resolve on each access.
            if let data = try? url.bookmarkData(options: .minimalBookmark, includingResourceValuesForKeys: nil, relativeTo: nil) {
                let defaults = UserDefaults.standard
                let prefix = Self.prefix
                let existing = defaults.dictionaryRepresentation().first { key, value in
                    key.hasPrefix(prefix) && (value as? Data) == data
                }
                if let existing = existing { result = String(existing.key.dropFirst(prefix.count)) }
                else { result = UUID().uuidString.lowercased(); defaults.set(data, forKey: prefix + result) }
            }
        }
        result.withCString { psysonic_local_root_selected($0) }
    }

    private static func root(_ id: String) throws -> URL {
        guard let data = UserDefaults.standard.data(forKey: prefix + id) else { throw CocoaError(.fileReadNoPermission) }
        var stale = false
        let url = try URL(resolvingBookmarkData: data, options: [], relativeTo: nil, bookmarkDataIsStale: &stale)
        guard url.startAccessingSecurityScopedResource() else { throw CocoaError(.fileReadNoPermission) }
        if stale, let replacement = try? url.bookmarkData(options: .minimalBookmark, includingResourceValuesForKeys: nil, relativeTo: nil) {
            UserDefaults.standard.set(replacement, forKey: prefix + id)
        }
        return url
    }
    private static func json(_ value: Any) -> NSString? {
        guard let data = try? JSONSerialization.data(withJSONObject: value), let string = String(data: data, encoding: .utf8) else { return nil }
        return string as NSString
    }
    @objc static func list(_ id: NSString) -> NSString? {
        do {
            let url = try root(id as String)
            defer { url.stopAccessingSecurityScopedResource() }
            let keys: Set<URLResourceKey> = [.isDirectoryKey, .isRegularFileKey, .isSymbolicLinkKey, .fileSizeKey, .contentModificationDateKey]
            var failed = false
            let canonicalRoot = url.resolvingSymlinksInPath().standardizedFileURL
            guard let enumerator = FileManager.default.enumerator(at: canonicalRoot, includingPropertiesForKeys: Array(keys),
                options: [.skipsPackageDescendants], errorHandler: { _, _ in failed = true; return false }) else { return nil }
            let base = canonicalRoot.path + "/"
            var entries: [[String: Any]] = []
            for case let child as URL in enumerator {
                let values = try child.resourceValues(forKeys: keys)
                if values.isSymbolicLink == true { enumerator.skipDescendants(); continue }
                guard values.isDirectory == true || values.isRegularFile == true else { continue }
                guard child.standardizedFileURL.path.hasPrefix(base) else { return nil }
                let relative = String(child.standardizedFileURL.path.dropFirst(base.count))
                entries.append(["locator": relative, "relativePath": relative, "directory": values.isDirectory == true,
                                "size": values.fileSize ?? 0,
                                "modifiedMs": Int64((values.contentModificationDate?.timeIntervalSince1970 ?? 0) * 1000)])
            }
            guard !failed else { return nil }
            return json(["name": url.lastPathComponent, "entries": entries])
        } catch { return nil }
    }

    @objc static func open(_ id: NSString, locator: NSString) -> NSString? {
        let relative = locator as String
        guard !relative.isEmpty, relative.split(separator: "/", omittingEmptySubsequences: false).allSatisfy({ !$0.isEmpty && $0 != "." && $0 != ".." }) else { return nil }
        do {
            let root = try root(id as String)
            var keep = false
            defer { if !keep { root.stopAccessingSecurityScopedResource() } }
            let canonicalRoot = root.resolvingSymlinksInPath().standardizedFileURL
            let child = canonicalRoot.appendingPathComponent(relative).standardizedFileURL
            let resolved = child.resolvingSymlinksInPath().standardizedFileURL
            guard resolved.path == child.path,
                  resolved.path.hasPrefix(canonicalRoot.path + "/") else { return nil }
            let values = try child.resourceValues(forKeys: [.isRegularFileKey, .isUbiquitousItemKey, .ubiquitousItemDownloadingStatusKey])
            guard values.isRegularFile == true else { return nil }
            if values.isUbiquitousItem == true && values.ubiquitousItemDownloadingStatus != .current { return nil }
            var fd: Int32 = -1
            var error: NSError?
            NSFileCoordinator().coordinate(readingItemAt: child, options: .withoutChanges, error: &error) { readable in
                fd = Darwin.open(readable.path, O_RDONLY | O_NOFOLLOW)
            }
            guard error == nil, fd >= 0 else { if fd >= 0 { Darwin.close(fd) }; return nil }
            guard lseek(fd, 0, SEEK_END) >= 0, lseek(fd, 0, SEEK_SET) >= 0 else { Darwin.close(fd); return nil }
            let token = UUID().uuidString
            lock.lock(); scopes[token] = root; lock.unlock()
            keep = true
            return json(["fd": fd, "token": token])
        } catch { return nil }
    }
    @objc static func release(_ token: NSString) {
        lock.lock(); let url = scopes.removeValue(forKey: token as String); lock.unlock()
        url?.stopAccessingSecurityScopedResource()
    }
}
