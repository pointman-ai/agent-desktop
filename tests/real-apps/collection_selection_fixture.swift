import AppKit

/// Drawn inside the item, clickable like a file's icon: it advertises `AXOpen`
/// and is not what the collection selects.
final class Picture: NSView {
    var name = ""
    override func draw(_ rect: NSRect) {
        NSColor.systemBlue.setFill()
        bounds.fill()
    }
    override func isAccessibilityElement() -> Bool { true }
    override func accessibilityRole() -> NSAccessibility.Role? { .image }
    override func accessibilityLabel() -> String? { name }
    override func accessibilityActionNames() -> [NSAccessibility.Action] {
        [NSAccessibility.Action(rawValue: "AXOpen")]
    }
    override func accessibilityPerformAction(_ action: NSAccessibility.Action) {
        NSLog("MUTATION opened %@", name)
    }
}

final class Item: NSCollectionViewItem {
    let picture = Picture(frame: NSRect(x: 8, y: 8, width: 64, height: 64))
    override func loadView() {
        view = NSView(frame: NSRect(x: 0, y: 0, width: 80, height: 80))
        view.addSubview(picture)
    }
}

final class Shelf: NSObject, NSCollectionViewDataSource, NSCollectionViewDelegate {
    let names = ["First", "Second", "Third"]
    func collectionView(_ view: NSCollectionView, numberOfItemsInSection section: Int) -> Int { names.count }
    func collectionView(_ view: NSCollectionView, itemForRepresentedObjectAt path: IndexPath) -> NSCollectionViewItem {
        let item = view.makeItem(withIdentifier: .init("item"), for: path) as! Item
        item.picture.name = names[path.item]
        return item
    }
    func collectionView(_ view: NSCollectionView, didSelectItemsAt paths: Set<IndexPath>) {
        NSLog("MUTATION selected %@", paths.map { names[$0.item] }.joined(separator: ","))
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let window = NSWindow(contentRect: NSRect(x: 300, y: 200, width: 400, height: 240),
                      styleMask: [.titled], backing: .buffered, defer: false)
window.title = "AD Reliability Collection Selection"
let layout = NSCollectionViewFlowLayout()
layout.itemSize = NSSize(width: 80, height: 80)
let shelf = Shelf()
let collection = NSCollectionView(frame: window.contentView!.bounds)
collection.collectionViewLayout = layout
collection.isSelectable = true
collection.register(Item.self, forItemWithIdentifier: .init("item"))
collection.dataSource = shelf
collection.delegate = shelf
let scroll = NSScrollView(frame: window.contentView!.bounds)
scroll.documentView = collection
window.contentView?.addSubview(scroll)
window.orderBack(nil)
NSLog("READY pid=%d", ProcessInfo.processInfo.processIdentifier)
app.run()
