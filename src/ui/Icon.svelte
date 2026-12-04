<script lang="ts" module>
  import {
    BookOpen,
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    Contrast,
    File,
    FilePlus,
    FileText,
    Files,
    Folder,
    FolderOpen,
    FolderPlus,
    FolderSearch,
    House,
    Image,
    Menu,
    Monitor,
    Moon,
    Palette,
    Pencil,
    Pin,
    PinOff,
    Plus,
    Save,
    Search,
    SpellCheck,
    Settings2,
    Star,
    Sun,
    Trash2,
    X,
    ZoomIn,
    ZoomOut,
  } from "@lucide/svelte";

  const icons = {
    book: BookOpen,
    check: Check,
    chevronDown: ChevronDown,
    chevronLeft: ChevronLeft,
    chevronRight: ChevronRight,
    contrast: Contrast,
    file: File,
    filePlus: FilePlus,
    fileText: FileText,
    files: Files,
    folder: Folder,
    folderOpen: FolderOpen,
    folderPlus: FolderPlus,
    folderSearch: FolderSearch,
    home: House,
    image: Image,
    menu: Menu,
    monitor: Monitor,
    moon: Moon,
    palette: Palette,
    pencil: Pencil,
    pin: Pin,
    pinOff: PinOff,
    plus: Plus,
    save: Save,
    search: Search,
    spelling: SpellCheck,
    settings: Settings2,
    star: Star,
    sun: Sun,
    trash: Trash2,
    x: X,
    zoomIn: ZoomIn,
    zoomOut: ZoomOut,
  };

  export type IconName = keyof typeof icons;
</script>

<script lang="ts">
  let { name, size = 16 }: { name: IconName; size?: number } = $props();
  const Glyph = $derived(icons[name]);
</script>

<Glyph {size} strokeWidth={1.5} aria-hidden="true" />
