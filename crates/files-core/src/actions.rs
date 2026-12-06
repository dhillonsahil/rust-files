use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionCategory {
    Navigation,
    Tabs,
    DualPane,
    FileSystem,
    Selection,
    Display,
    Archives,
    Git,
    Tags,
    Shelf,
    Tools,
    Window,
}

impl ActionCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Navigation => "Navigation",
            Self::Tabs => "Tabs",
            Self::DualPane => "Dual Pane",
            Self::FileSystem => "File Operations",
            Self::Selection => "Selection",
            Self::Display => "View & Layout",
            Self::Archives => "Archives",
            Self::Git => "Git",
            Self::Tags => "Tags",
            Self::Shelf => "Shelf",
            Self::Tools => "Open & Tools",
            Self::Window => "Window & Appearance",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandCode {
    // Navigation
    NavigateBack,
    NavigateForward,
    NavigateUp,
    NavigateHome,
    RefreshItems,
    EditPath,
    FocusSearch,
    // Tabs
    NewTab,
    CloseSelectedTab,
    ReopenClosedTab,
    DuplicateTab,
    NextTab,
    PreviousTab,
    CloseOtherTabs,
    CloseTabsToLeft,
    CloseTabsToRight,
    CloseAllTabs,
    NewWindow,
    // Dual Pane
    ToggleDualPane,
    SplitPaneVertically,
    SplitPaneHorizontally,
    FocusOtherPane,
    CloseActivePane,
    OpenCurrentFolderInOtherPane,
    OpenSelectionInNewTab,
    OpenSelectionInOtherPane,
    // File System
    OpenItem,
    OpenFileLocation,
    AddItem,
    CreateFolder,
    CreateFile,
    CreateFolderWithSelection,
    CreateShortcut,
    CutItem,
    CopyItem,
    PasteItem,
    PasteItemAsShortcut,
    CopyPath,
    CopyPathWithQuotes,
    Rename,
    BulkRename,
    DeleteItem,
    DeleteItemPermanently,
    EmptyRecycleBin,
    RestoreRecycleBin,
    RestoreAllRecycleBin,
    FlattenFolder,
    CreateAlternateDataStream,
    RunAsAdmin,
    RunWithPowerShell,
    EditInNotepad,
    RotateLeft,
    RotateRight,
    SetAsWallpaper,
    // Selection
    SelectAll,
    ClearSelection,
    InvertSelection,
    // Display & Show
    LayoutDetails,
    LayoutList,
    LayoutCards,
    LayoutGrid,
    LayoutColumns,
    LayoutGallery,
    LayoutAdaptive,
    ToggleSidebar,
    ToggleSidebarCompact,
    ToggleInfoPane,
    TogglePreviewPane,
    ToggleDetailsPane,
    ToggleShelfPane,
    ToggleFilterHeader,
    ToggleToolbar,
    ToggleHiddenItems,
    ToggleFileExtensions,
    ToggleDotFiles,
    OpenInExplorer,
    // Archives
    CompressIntoArchive,
    CompressIntoZip,
    CompressIntoSevenZip,
    DecompressArchive,
    DecompressArchiveHere,
    DecompressArchiveHereSmart,
    DecompressArchiveToChildFolder,
    // Git
    GitInit,
    GitClone,
    GitFetch,
    GitPull,
    GitPush,
    GitSync,
    GitNewBranch,
    // Tags
    RemoveTags,
    PinToSidebar,
    // Shelf
    CopyFromShelf,
    CutFromShelf,
    ClearShelf,
    // Tools & Open
    OpenProperties,
    OpenClassicProperties,
    OpenTerminal,
    OpenTerminalAsAdmin,
    OpenInIDE,
    OpenCommandPalette,
    OpenSettings,
    Undo,
    Redo,
    // Window & Theme
    ToggleFullScreen,
    ToggleCompactOverlay,
    ToggleAppTheme,
}

#[derive(Debug, Clone)]
pub struct ActionDef {
    pub code: CommandCode,
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub category: ActionCategory,
    pub default_hotkey: &'static str,
    pub icon_glyph: &'static str,
}

pub fn all_actions() -> Vec<ActionDef> {
    use ActionCategory::*;
    use CommandCode::*;
    vec![
        // Navigation
        ActionDef { code: NavigateBack, id: "NavigateBack", label: "Back", description: "Navigate back in history", category: Navigation, default_hotkey: "Alt+Left", icon_glyph: "\u{E72B}" },
        ActionDef { code: NavigateForward, id: "NavigateForward", label: "Forward", description: "Navigate forward in history", category: Navigation, default_hotkey: "Alt+Right", icon_glyph: "\u{E72A}" },
        ActionDef { code: NavigateUp, id: "NavigateUp", label: "Up", description: "Navigate to parent folder", category: Navigation, default_hotkey: "Alt+Up", icon_glyph: "\u{E74A}" },
        ActionDef { code: NavigateHome, id: "NavigateHome", label: "Home", description: "Navigate to Home page", category: Navigation, default_hotkey: "Alt+Home", icon_glyph: "\u{E80F}" },
        ActionDef { code: RefreshItems, id: "RefreshItems", label: "Refresh", description: "Reload current directory", category: Navigation, default_hotkey: "F5", icon_glyph: "\u{E72C}" },
        ActionDef { code: EditPath, id: "EditPath", label: "Edit path", description: "Focus and edit address bar path", category: Navigation, default_hotkey: "Ctrl+L", icon_glyph: "\u{E70F}" },
        ActionDef { code: FocusSearch, id: "FocusSearch", label: "Search", description: "Focus search bar", category: Navigation, default_hotkey: "Ctrl+E", icon_glyph: "\u{E721}" },
        // Tabs
        ActionDef { code: NewTab, id: "NewTab", label: "New tab", description: "Open a new tab", category: Tabs, default_hotkey: "Ctrl+T", icon_glyph: "\u{E710}" },
        ActionDef { code: CloseSelectedTab, id: "CloseSelectedTab", label: "Close tab", description: "Close active tab", category: Tabs, default_hotkey: "Ctrl+W", icon_glyph: "\u{E711}" },
        ActionDef { code: ReopenClosedTab, id: "ReopenClosedTab", label: "Reopen closed tab", description: "Restore most recently closed tab", category: Tabs, default_hotkey: "Ctrl+Shift+T", icon_glyph: "\u{E845}" },
        ActionDef { code: DuplicateTab, id: "DuplicateTab", label: "Duplicate tab", description: "Duplicate active tab", category: Tabs, default_hotkey: "Ctrl+Shift+D", icon_glyph: "\u{E8C8}" },
        ActionDef { code: NextTab, id: "NextTab", label: "Next tab", description: "Switch to next tab", category: Tabs, default_hotkey: "Ctrl+Tab", icon_glyph: "\u{E72A}" },
        ActionDef { code: PreviousTab, id: "PreviousTab", label: "Previous tab", description: "Switch to previous tab", category: Tabs, default_hotkey: "Ctrl+Shift+Tab", icon_glyph: "\u{E72B}" },
        ActionDef { code: CloseOtherTabs, id: "CloseOtherTabs", label: "Close other tabs", description: "Close all tabs except active", category: Tabs, default_hotkey: "", icon_glyph: "\u{E711}" },
        ActionDef { code: CloseTabsToLeft, id: "CloseTabsToLeft", label: "Close tabs to left", description: "Close tabs before active tab", category: Tabs, default_hotkey: "", icon_glyph: "\u{E711}" },
        ActionDef { code: CloseTabsToRight, id: "CloseTabsToRight", label: "Close tabs to right", description: "Close tabs after active tab", category: Tabs, default_hotkey: "", icon_glyph: "\u{E711}" },
        ActionDef { code: CloseAllTabs, id: "CloseAllTabs", label: "Close all tabs", description: "Close all open tabs and reset to Home", category: Tabs, default_hotkey: "", icon_glyph: "\u{E711}" },
        ActionDef { code: NewWindow, id: "NewWindow", label: "New window", description: "Launch a new FilesRS window", category: Tabs, default_hotkey: "Ctrl+N", icon_glyph: "\u{E8A7}" },
        // Dual Pane
        ActionDef { code: ToggleDualPane, id: "ToggleDualPane", label: "Toggle dual pane", description: "Show or hide secondary pane", category: DualPane, default_hotkey: "Ctrl+Shift+S", icon_glyph: "\u{E8A9}" },
        ActionDef { code: SplitPaneVertically, id: "SplitPaneVertically", label: "Split vertically", description: "Arrange dual panes side-by-side", category: DualPane, default_hotkey: "", icon_glyph: "\u{E8A9}" },
        ActionDef { code: SplitPaneHorizontally, id: "SplitPaneHorizontally", label: "Split horizontally", description: "Arrange dual panes top-and-bottom", category: DualPane, default_hotkey: "", icon_glyph: "\u{E8A9}" },
        ActionDef { code: FocusOtherPane, id: "FocusOtherPane", label: "Switch active pane", description: "Move focus between left and right panes", category: DualPane, default_hotkey: "F6", icon_glyph: "\u{E8AB}" },
        ActionDef { code: CloseActivePane, id: "CloseActivePane", label: "Close active pane", description: "Close the currently focused pane", category: DualPane, default_hotkey: "", icon_glyph: "\u{E711}" },
        ActionDef { code: OpenCurrentFolderInOtherPane, id: "OpenCurrentFolderInOtherPane", label: "Open folder in other pane", description: "Sync current folder to secondary pane", category: DualPane, default_hotkey: "", icon_glyph: "\u{E8A9}" },
        ActionDef { code: OpenSelectionInNewTab, id: "OpenSelectionInNewTab", label: "Open in new tab", description: "Open selected folder in a new tab", category: DualPane, default_hotkey: "", icon_glyph: "\u{E710}" },
        ActionDef { code: OpenSelectionInOtherPane, id: "OpenSelectionInOtherPane", label: "Open in other pane", description: "Open selected folder in secondary pane", category: DualPane, default_hotkey: "", icon_glyph: "\u{E8A9}" },
        // File System
        ActionDef { code: OpenItem, id: "OpenItem", label: "Open", description: "Open selected file or folder", category: FileSystem, default_hotkey: "Enter", icon_glyph: "\u{E8E5}" },
        ActionDef { code: OpenFileLocation, id: "OpenFileLocation", label: "Open file location", description: "Navigate to item's parent folder", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E8DA}" },
        ActionDef { code: AddItem, id: "AddItem", label: "New item", description: "Open New Item dialog (file/folder/shortcut)", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E710}" },
        ActionDef { code: CreateFolder, id: "CreateFolder", label: "New folder", description: "Create a new folder", category: FileSystem, default_hotkey: "Ctrl+Shift+N", icon_glyph: "\u{E8F4}" },
        ActionDef { code: CreateFile, id: "CreateFile", label: "New file", description: "Create a new empty file", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E8A5}" },
        ActionDef { code: CreateFolderWithSelection, id: "CreateFolderWithSelection", label: "New folder with selection", description: "Group selected items into a new folder", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E8F4}" },
        ActionDef { code: CreateShortcut, id: "CreateShortcut", label: "Create shortcut", description: "Create a .lnk shortcut", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E71B}" },
        ActionDef { code: CutItem, id: "CutItem", label: "Cut", description: "Cut selected items to clipboard", category: FileSystem, default_hotkey: "Ctrl+X", icon_glyph: "\u{E8C6}" },
        ActionDef { code: CopyItem, id: "CopyItem", label: "Copy", description: "Copy selected items to clipboard", category: FileSystem, default_hotkey: "Ctrl+C", icon_glyph: "\u{E8C8}" },
        ActionDef { code: PasteItem, id: "PasteItem", label: "Paste", description: "Paste items from clipboard", category: FileSystem, default_hotkey: "Ctrl+V", icon_glyph: "\u{E77F}" },
        ActionDef { code: PasteItemAsShortcut, id: "PasteItemAsShortcut", label: "Paste shortcut", description: "Paste clipboard items as .lnk shortcuts", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E71B}" },
        ActionDef { code: CopyPath, id: "CopyPath", label: "Copy path", description: "Copy selected path(s) to clipboard", category: FileSystem, default_hotkey: "Ctrl+Shift+C", icon_glyph: "\u{E71B}" },
        ActionDef { code: CopyPathWithQuotes, id: "CopyPathWithQuotes", label: "Copy as path (quoted)", description: "Copy quoted path(s) to clipboard", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E71B}" },
        ActionDef { code: Rename, id: "Rename", label: "Rename", description: "Rename selected item", category: FileSystem, default_hotkey: "F2", icon_glyph: "\u{E8AC}" },
        ActionDef { code: BulkRename, id: "BulkRename", label: "Bulk rename", description: "Rename multiple selected items with patterns/regex", category: FileSystem, default_hotkey: "Ctrl+F2", icon_glyph: "\u{E8AC}" },
        ActionDef { code: DeleteItem, id: "DeleteItem", label: "Delete", description: "Move selected items to Recycle Bin", category: FileSystem, default_hotkey: "Delete", icon_glyph: "\u{E74D}" },
        ActionDef { code: DeleteItemPermanently, id: "DeleteItemPermanently", label: "Delete permanently", description: "Permanently delete selected items", category: FileSystem, default_hotkey: "Shift+Delete", icon_glyph: "\u{E74D}" },
        ActionDef { code: EmptyRecycleBin, id: "EmptyRecycleBin", label: "Empty Recycle Bin", description: "Permanently empty Windows Recycle Bin", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E74D}" },
        ActionDef { code: RestoreRecycleBin, id: "RestoreRecycleBin", label: "Restore selected", description: "Restore selected items from Recycle Bin", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E845}" },
        ActionDef { code: RestoreAllRecycleBin, id: "RestoreAllRecycleBin", label: "Restore all", description: "Restore all items from Recycle Bin", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E845}" },
        ActionDef { code: FlattenFolder, id: "FlattenFolder", label: "Flatten folder", description: "Move all nested files up into current folder", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E8B7}" },
        ActionDef { code: CreateAlternateDataStream, id: "CreateAlternateDataStream", label: "Create alternate stream", description: "Create an NTFS Alternate Data Stream on selected item", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E8A5}" },
        ActionDef { code: RunAsAdmin, id: "RunAsAdmin", label: "Run as administrator", description: "Launch item with elevated privileges", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E7EF}" },
        ActionDef { code: RunWithPowerShell, id: "RunWithPowerShell", label: "Run with PowerShell", description: "Execute script in PowerShell", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E756}" },
        ActionDef { code: EditInNotepad, id: "EditInNotepad", label: "Edit in Notepad", description: "Open selected file in Notepad", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E70F}" },
        ActionDef { code: RotateLeft, id: "RotateLeft", label: "Rotate left", description: "Rotate selected image 90 degrees counter-clockwise", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E7AD}" },
        ActionDef { code: RotateRight, id: "RotateRight", label: "Rotate right", description: "Rotate selected image 90 degrees clockwise", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E7AD}" },
        ActionDef { code: SetAsWallpaper, id: "SetAsWallpaper", label: "Set as desktop background", description: "Set selected image as Windows desktop wallpaper", category: FileSystem, default_hotkey: "", icon_glyph: "\u{E91B}" },
        // Selection
        ActionDef { code: SelectAll, id: "SelectAll", label: "Select all", description: "Select all items in view", category: Selection, default_hotkey: "Ctrl+A", icon_glyph: "\u{E8B3}" },
        ActionDef { code: ClearSelection, id: "ClearSelection", label: "Clear selection", description: "Deselect all items", category: Selection, default_hotkey: "Escape", icon_glyph: "\u{E8E6}" },
        ActionDef { code: InvertSelection, id: "InvertSelection", label: "Invert selection", description: "Invert current item selection", category: Selection, default_hotkey: "", icon_glyph: "\u{E8B3}" },
        // Display
        ActionDef { code: LayoutDetails, id: "LayoutDetails", label: "Details view", description: "Switch to Details table view", category: Display, default_hotkey: "Ctrl+Shift+1", icon_glyph: "\u{E8FD}" },
        ActionDef { code: LayoutList, id: "LayoutList", label: "List view", description: "Switch to compact List view", category: Display, default_hotkey: "Ctrl+Shift+2", icon_glyph: "\u{E8FD}" },
        ActionDef { code: LayoutCards, id: "LayoutCards", label: "Cards view", description: "Switch to Cards view", category: Display, default_hotkey: "Ctrl+Shift+3", icon_glyph: "\u{F0E2}" },
        ActionDef { code: LayoutGrid, id: "LayoutGrid", label: "Grid view", description: "Switch to Grid thumbnails view", category: Display, default_hotkey: "Ctrl+Shift+4", icon_glyph: "\u{F0E2}" },
        ActionDef { code: LayoutColumns, id: "LayoutColumns", label: "Columns view", description: "Switch to Miller Columns view", category: Display, default_hotkey: "Ctrl+Shift+5", icon_glyph: "\u{E8A9}" },
        ActionDef { code: LayoutGallery, id: "LayoutGallery", label: "Gallery view", description: "Switch to Gallery media view grouped by date", category: Display, default_hotkey: "Ctrl+Shift+6", icon_glyph: "\u{E91B}" },
        ActionDef { code: LayoutAdaptive, id: "LayoutAdaptive", label: "Adaptive layout", description: "Auto-select best layout for folder content", category: Display, default_hotkey: "Ctrl+Shift+7", icon_glyph: "\u{E945}" },
        ActionDef { code: ToggleSidebar, id: "ToggleSidebar", label: "Toggle sidebar", description: "Show or hide navigation sidebar", category: Display, default_hotkey: "Ctrl+B", icon_glyph: "\u{E700}" },
        ActionDef { code: ToggleSidebarCompact, id: "ToggleSidebarCompact", label: "Compact sidebar", description: "Cycle Expanded / Compact / Hidden sidebar", category: Display, default_hotkey: "Ctrl+Alt+B", icon_glyph: "\u{E700}" },
        ActionDef { code: OpenInExplorer, id: "OpenInExplorer", label: "Open in File Explorer", description: "Reveal current folder in Windows File Explorer", category: Tools, default_hotkey: "", icon_glyph: "\u{E8DA}" },
        ActionDef { code: ToggleInfoPane, id: "ToggleInfoPane", label: "Toggle preview pane", description: "Show or hide details & preview pane", category: Display, default_hotkey: "Ctrl+P", icon_glyph: "\u{E89F}" },
        ActionDef { code: TogglePreviewPane, id: "TogglePreviewPane", label: "Show preview tab", description: "Open info pane on Preview tab", category: Display, default_hotkey: "Alt+P", icon_glyph: "\u{E8A1}" },
        ActionDef { code: ToggleDetailsPane, id: "ToggleDetailsPane", label: "Show details tab", description: "Open info pane on Details tab", category: Display, default_hotkey: "Alt+Shift+P", icon_glyph: "\u{E946}" },
        ActionDef { code: ToggleShelfPane, id: "ToggleShelfPane", label: "Toggle shelf", description: "Show or hide Shelf staging drawer", category: Display, default_hotkey: "Ctrl+Shift+B", icon_glyph: "\u{E7B8}" },
        ActionDef { code: ToggleFilterHeader, id: "ToggleFilterHeader", label: "Toggle filter", description: "Show or hide quick filter bar", category: Display, default_hotkey: "Ctrl+F", icon_glyph: "\u{E71C}" },
        ActionDef { code: ToggleToolbar, id: "ToggleToolbar", label: "Toggle toolbar", description: "Show or hide action toolbar", category: Display, default_hotkey: "", icon_glyph: "\u{E713}" },
        ActionDef { code: ToggleHiddenItems, id: "ToggleHiddenItems", label: "Toggle hidden items", description: "Show or hide hidden files and folders", category: Display, default_hotkey: "Ctrl+H", icon_glyph: "\u{ED1A}" },
        ActionDef { code: ToggleFileExtensions, id: "ToggleFileExtensions", label: "Toggle file extensions", description: "Show or hide filename extensions", category: Display, default_hotkey: "", icon_glyph: "\u{E8A5}" },
        ActionDef { code: ToggleDotFiles, id: "ToggleDotFiles", label: "Toggle dotfiles", description: "Show or hide files starting with '.'", category: Display, default_hotkey: "", icon_glyph: "\u{E8A5}" },
        // Archives
        ActionDef { code: CompressIntoArchive, id: "CompressIntoArchive", label: "Create archive...", description: "Configure archive format, compression and password", category: Archives, default_hotkey: "", icon_glyph: "\u{F012}" },
        ActionDef { code: CompressIntoZip, id: "CompressIntoZip", label: "Compress to ZIP", description: "Quickly compress selected items into .zip", category: Archives, default_hotkey: "", icon_glyph: "\u{F012}" },
        ActionDef { code: CompressIntoSevenZip, id: "CompressIntoSevenZip", label: "Compress to 7z", description: "Quickly compress selected items into .7z", category: Archives, default_hotkey: "", icon_glyph: "\u{F012}" },
        ActionDef { code: DecompressArchive, id: "DecompressArchive", label: "Extract archive...", description: "Extract archive to chosen destination", category: Archives, default_hotkey: "", icon_glyph: "\u{F012}" },
        ActionDef { code: DecompressArchiveHere, id: "DecompressArchiveHere", label: "Extract here", description: "Extract archive contents into current folder", category: Archives, default_hotkey: "", icon_glyph: "\u{F012}" },
        ActionDef { code: DecompressArchiveHereSmart, id: "DecompressArchiveHereSmart", label: "Extract here (Smart)", description: "Extract directly if single root, else into subfolder", category: Archives, default_hotkey: "", icon_glyph: "\u{F012}" },
        ActionDef { code: DecompressArchiveToChildFolder, id: "DecompressArchiveToChildFolder", label: "Extract to subfolder", description: "Extract archive into folder named after archive", category: Archives, default_hotkey: "", icon_glyph: "\u{F012}" },
        // Git
        ActionDef { code: GitInit, id: "GitInit", label: "Git Init", description: "Initialize a Git repository in current folder", category: Git, default_hotkey: "", icon_glyph: "\u{E943}" },
        ActionDef { code: GitClone, id: "GitClone", label: "Git Clone...", description: "Clone a remote Git repository", category: Git, default_hotkey: "", icon_glyph: "\u{E943}" },
        ActionDef { code: GitFetch, id: "GitFetch", label: "Git Fetch", description: "Fetch remote updates", category: Git, default_hotkey: "", icon_glyph: "\u{E896}" },
        ActionDef { code: GitPull, id: "GitPull", label: "Git Pull", description: "Pull remote commits", category: Git, default_hotkey: "", icon_glyph: "\u{E896}" },
        ActionDef { code: GitPush, id: "GitPush", label: "Git Push", description: "Push local commits to remote", category: Git, default_hotkey: "", icon_glyph: "\u{E898}" },
        ActionDef { code: GitSync, id: "GitSync", label: "Git Sync", description: "Pull then push changes", category: Git, default_hotkey: "", icon_glyph: "\u{E895}" },
        ActionDef { code: GitNewBranch, id: "GitNewBranch", label: "Create Git branch...", description: "Create and checkout a new branch", category: Git, default_hotkey: "", icon_glyph: "\u{E943}" },
        // Tags
        ActionDef { code: RemoveTags, id: "RemoveTags", label: "Remove all tags", description: "Clear all file tags on selected items", category: Tags, default_hotkey: "", icon_glyph: "\u{E8EC}" },
        ActionDef { code: PinToSidebar, id: "PinToSidebar", label: "Pin to Sidebar", description: "Pin folder to Sidebar Pinned section", category: Tags, default_hotkey: "", icon_glyph: "\u{E718}" },
        // Shelf
        ActionDef { code: CopyFromShelf, id: "CopyFromShelf", label: "Copy from Shelf here", description: "Copy all Shelf items into current folder", category: Shelf, default_hotkey: "", icon_glyph: "\u{E8C8}" },
        ActionDef { code: CutFromShelf, id: "CutFromShelf", label: "Move from Shelf here", description: "Move all Shelf items into current folder", category: Shelf, default_hotkey: "", icon_glyph: "\u{E8C6}" },
        ActionDef { code: ClearShelf, id: "ClearShelf", label: "Clear Shelf", description: "Remove all items from Shelf", category: Shelf, default_hotkey: "", icon_glyph: "\u{E74D}" },
        // Tools
        ActionDef { code: OpenProperties, id: "OpenProperties", label: "Properties", description: "Open FilesRS Properties window", category: Tools, default_hotkey: "Alt+Enter", icon_glyph: "\u{E946}" },
        ActionDef { code: OpenClassicProperties, id: "OpenClassicProperties", label: "Windows Properties", description: "Open classic Windows Shell Properties dialog", category: Tools, default_hotkey: "Ctrl+Shift+Enter", icon_glyph: "\u{E946}" },
        ActionDef { code: OpenTerminal, id: "OpenTerminal", label: "Open in Terminal", description: "Open Windows Terminal / PowerShell here", category: Tools, default_hotkey: "Ctrl+`", icon_glyph: "\u{E756}" },
        ActionDef { code: OpenTerminalAsAdmin, id: "OpenTerminalAsAdmin", label: "Open Terminal as Admin", description: "Open elevated Terminal here", category: Tools, default_hotkey: "", icon_glyph: "\u{E756}" },
        ActionDef { code: OpenInIDE, id: "OpenInIDE", label: "Open in IDE", description: "Open current folder in configured IDE", category: Tools, default_hotkey: "", icon_glyph: "\u{E943}" },
        ActionDef { code: OpenCommandPalette, id: "OpenCommandPalette", label: "Command Palette", description: "Open fuzzy Command Palette", category: Tools, default_hotkey: "Ctrl+Shift+P", icon_glyph: "\u{E756}" },
        ActionDef { code: OpenSettings, id: "OpenSettings", label: "Settings", description: "Open FilesRS Settings", category: Tools, default_hotkey: "Ctrl+,", icon_glyph: "\u{E713}" },
        ActionDef { code: Undo, id: "Undo", label: "Undo", description: "Undo last file operation", category: Tools, default_hotkey: "Ctrl+Z", icon_glyph: "\u{E7A7}" },
        ActionDef { code: Redo, id: "Redo", label: "Redo", description: "Redo last undone file operation", category: Tools, default_hotkey: "Ctrl+Y", icon_glyph: "\u{E7A6}" },
        // Window
        ActionDef { code: ToggleFullScreen, id: "ToggleFullScreen", label: "Toggle fullscreen", description: "Enter or exit fullscreen mode", category: Window, default_hotkey: "F11", icon_glyph: "\u{E740}" },
        ActionDef { code: ToggleCompactOverlay, id: "ToggleCompactOverlay", label: "Always on top (Compact)", description: "Pin window above other windows", category: Window, default_hotkey: "Ctrl+Alt+T", icon_glyph: "\u{E8A7}" },
        ActionDef { code: ToggleAppTheme, id: "ToggleAppTheme", label: "Toggle Dark/Light theme", description: "Switch between Dark and Light mode", category: Window, default_hotkey: "", icon_glyph: "\u{E793}" },
    ]
}

pub fn effective_hotkey(action: &ActionDef, custom: &HashMap<String, String>) -> String {
    custom
        .get(action.id)
        .cloned()
        .unwrap_or_else(|| action.default_hotkey.to_string())
}

pub fn fuzzy_match_score(query: &str, text: &str) -> Option<i32> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Some(0);
    }
    let t = text.to_ascii_lowercase();
    if t == q {
        return Some(1000);
    }
    if t.starts_with(&q) {
        return Some(800 - t.len() as i32);
    }
    if let Some(idx) = t.find(&q) {
        return Some(500 - idx as i32);
    }
    let mut qi = q.chars().peekable();
    let mut score = 0;
    let mut consecutive = 0;
    for ch in t.chars() {
        if qi.peek() == Some(&ch) {
            qi.next();
            consecutive += 1;
            score += 10 + consecutive * 5;
        } else {
            consecutive = 0;
        }
    }
    if qi.peek().is_none() {
        Some(score)
    } else {
        None
    }
}
