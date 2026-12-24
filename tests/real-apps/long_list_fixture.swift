import AppKit

/// A background window with a long list and, with `button`, a menu button for
/// the selected items after it. `long_list_fixture <icons|table|outline|browser>
/// <count> <button|no-button>` answers each line on stdin with how many
/// different items it has built.
let kind = CommandLine.arguments[1]
let count = Int(CommandLine.arguments[2])!
var built = Set<Int>()

func label(_ index: Int) -> NSView {
    built.insert(index)
    let cell = NSTableCellView()
    let text = NSTextField(labelWithString: "file \(index)")
    text.frame = NSRect(x: 0, y: 0, width: 200, height: 18)
    cell.addSubview(text)
    cell.textField = text
    return cell
}

final class Icon: NSCollectionViewItem {
    override func loadView() { view = NSView(frame: NSRect(x: 0, y: 0, width: 80, height: 80)) }
}

final class Files: NSObject, NSCollectionViewDataSource, NSTableViewDataSource, NSTableViewDelegate,
    NSOutlineViewDataSource, NSOutlineViewDelegate, NSBrowserDelegate
{
    func collectionView(_ view: NSCollectionView, numberOfItemsInSection section: Int) -> Int { count }
    func collectionView(_ view: NSCollectionView, itemForRepresentedObjectAt path: IndexPath) -> NSCollectionViewItem {
        built.insert(path.item)
        let item = view.makeItem(withIdentifier: .init("icon"), for: path)
        item.view.setAccessibilityElement(true)
        item.view.setAccessibilityRole(.image)
        item.view.setAccessibilityLabel("file \(path.item)")
        return item
    }

    func numberOfRows(in table: NSTableView) -> Int { count }
    func tableView(_ table: NSTableView, viewFor column: NSTableColumn?, row: Int) -> NSView? { label(row) }

    func outlineView(_ outline: NSOutlineView, numberOfChildrenOfItem item: Any?) -> Int { item == nil ? count : 0 }
    func outlineView(_ outline: NSOutlineView, child index: Int, ofItem item: Any?) -> Any { NSNumber(value: index) }
    func outlineView(_ outline: NSOutlineView, isItemExpandable item: Any) -> Bool { false }
    func outlineView(_ outline: NSOutlineView, viewFor column: NSTableColumn?, item: Any) -> NSView? {
        label((item as! NSNumber).intValue)
    }

    func browser(_ browser: NSBrowser, numberOfChildrenOfItem item: Any?) -> Int { item == nil ? count : 0 }
    func browser(_ browser: NSBrowser, child index: Int, ofItem item: Any?) -> Any { NSNumber(value: index) }
    func browser(_ browser: NSBrowser, isLeafItem item: Any?) -> Bool { true }
    func browser(_ browser: NSBrowser, objectValueForItem item: Any?) -> Any? {
        guard let index = (item as? NSNumber)?.intValue else { return nil }
        built.insert(index)
        return "file \(index)"
    }
}

let files = Files()
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let window = NSWindow(
    contentRect: NSRect(x: 200, y: 150, width: 500, height: 400),
    styleMask: [.titled], backing: .buffered, defer: false)
window.title = "Long list"
let content = window.contentView!
let frame = NSRect(x: 0, y: 40, width: 500, height: 360)
let scroll = NSScrollView(frame: frame)
scroll.hasVerticalScroller = true

switch kind {
case "icons":
    let layout = NSCollectionViewFlowLayout()
    layout.itemSize = NSSize(width: 80, height: 80)
    let icons = NSCollectionView(frame: scroll.bounds)
    icons.collectionViewLayout = layout
    icons.isSelectable = true
    icons.register(Icon.self, forItemWithIdentifier: .init("icon"))
    icons.dataSource = files
    scroll.documentView = icons
    content.addSubview(scroll)
case "browser":
    let browser = NSBrowser(frame: frame)
    browser.setCellClass(NSBrowserCell.self)
    browser.delegate = files
    content.addSubview(browser)
    browser.loadColumnZero()
default:
    let table = kind == "outline" ? NSOutlineView(frame: scroll.bounds) : NSTableView(frame: scroll.bounds)
    let column = NSTableColumn(identifier: .init("name"))
    column.width = 300
    table.addTableColumn(column)
    if let outline = table as? NSOutlineView {
        outline.outlineTableColumn = column
        outline.dataSource = files
        outline.delegate = files
    } else {
        table.dataSource = files
        table.delegate = files
    }
    scroll.documentView = table
    content.addSubview(scroll)
}

if CommandLine.arguments[3] == "button" {
    let button = NSPopUpButton(frame: NSRect(x: 10, y: 5, width: 120, height: 30), pullsDown: true)
    button.addItems(withTitles: ["Actions", "Open"])
    button.setAccessibilityHelp("Perform tasks with the selected items")
    content.addSubview(button)
}
window.orderBack(nil)

DispatchQueue.global().async {
    while readLine() != nil {
        let answer = DispatchQueue.main.sync { built.count }
        print(answer)
        fflush(stdout)
    }
    exit(0)
}
app.run()
