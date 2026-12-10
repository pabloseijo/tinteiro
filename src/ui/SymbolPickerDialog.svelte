<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  type Category = "greek" | "operators" | "relations" | "arrows" | "logic";

  interface SymbolEntry {
    command: string;
    glyph: string;
    category: Category;
  }

  const CATALOG: SymbolEntry[] = [
    // Greek
    { command: "\\alpha", glyph: "α", category: "greek" },
    { command: "\\beta", glyph: "β", category: "greek" },
    { command: "\\gamma", glyph: "γ", category: "greek" },
    { command: "\\delta", glyph: "δ", category: "greek" },
    { command: "\\epsilon", glyph: "ϵ", category: "greek" },
    { command: "\\varepsilon", glyph: "ε", category: "greek" },
    { command: "\\zeta", glyph: "ζ", category: "greek" },
    { command: "\\eta", glyph: "η", category: "greek" },
    { command: "\\theta", glyph: "θ", category: "greek" },
    { command: "\\lambda", glyph: "λ", category: "greek" },
    { command: "\\mu", glyph: "μ", category: "greek" },
    { command: "\\nu", glyph: "ν", category: "greek" },
    { command: "\\xi", glyph: "ξ", category: "greek" },
    { command: "\\pi", glyph: "π", category: "greek" },
    { command: "\\rho", glyph: "ρ", category: "greek" },
    { command: "\\sigma", glyph: "σ", category: "greek" },
    { command: "\\tau", glyph: "τ", category: "greek" },
    { command: "\\phi", glyph: "φ", category: "greek" },
    { command: "\\chi", glyph: "χ", category: "greek" },
    { command: "\\psi", glyph: "ψ", category: "greek" },
    { command: "\\omega", glyph: "ω", category: "greek" },
    { command: "\\Gamma", glyph: "Γ", category: "greek" },
    { command: "\\Delta", glyph: "Δ", category: "greek" },
    { command: "\\Theta", glyph: "Θ", category: "greek" },
    { command: "\\Lambda", glyph: "Λ", category: "greek" },
    { command: "\\Sigma", glyph: "Σ", category: "greek" },
    { command: "\\Phi", glyph: "Φ", category: "greek" },
    { command: "\\Psi", glyph: "Ψ", category: "greek" },
    { command: "\\Omega", glyph: "Ω", category: "greek" },
    // Operators
    { command: "\\pm", glyph: "±", category: "operators" },
    { command: "\\mp", glyph: "∓", category: "operators" },
    { command: "\\times", glyph: "×", category: "operators" },
    { command: "\\div", glyph: "÷", category: "operators" },
    { command: "\\cdot", glyph: "·", category: "operators" },
    { command: "\\circ", glyph: "∘", category: "operators" },
    { command: "\\sum", glyph: "∑", category: "operators" },
    { command: "\\prod", glyph: "∏", category: "operators" },
    { command: "\\int", glyph: "∫", category: "operators" },
    { command: "\\oint", glyph: "∮", category: "operators" },
    { command: "\\partial", glyph: "∂", category: "operators" },
    { command: "\\nabla", glyph: "∇", category: "operators" },
    { command: "\\infty", glyph: "∞", category: "operators" },
    { command: "\\sqrt{}", glyph: "√", category: "operators" },
    { command: "\\frac{}{}", glyph: "a/b", category: "operators" },
    // Relations
    { command: "\\leq", glyph: "≤", category: "relations" },
    { command: "\\geq", glyph: "≥", category: "relations" },
    { command: "\\neq", glyph: "≠", category: "relations" },
    { command: "\\approx", glyph: "≈", category: "relations" },
    { command: "\\equiv", glyph: "≡", category: "relations" },
    { command: "\\sim", glyph: "∼", category: "relations" },
    { command: "\\propto", glyph: "∝", category: "relations" },
    { command: "\\ll", glyph: "≪", category: "relations" },
    { command: "\\gg", glyph: "≫", category: "relations" },
    { command: "\\perp", glyph: "⊥", category: "relations" },
    { command: "\\parallel", glyph: "∥", category: "relations" },
    // Arrows
    { command: "\\rightarrow", glyph: "→", category: "arrows" },
    { command: "\\leftarrow", glyph: "←", category: "arrows" },
    { command: "\\leftrightarrow", glyph: "↔", category: "arrows" },
    { command: "\\Rightarrow", glyph: "⇒", category: "arrows" },
    { command: "\\Leftarrow", glyph: "⇐", category: "arrows" },
    { command: "\\Leftrightarrow", glyph: "⇔", category: "arrows" },
    { command: "\\mapsto", glyph: "↦", category: "arrows" },
    { command: "\\uparrow", glyph: "↑", category: "arrows" },
    { command: "\\downarrow", glyph: "↓", category: "arrows" },
    // Logic & Sets
    { command: "\\forall", glyph: "∀", category: "logic" },
    { command: "\\exists", glyph: "∃", category: "logic" },
    { command: "\\neg", glyph: "¬", category: "logic" },
    { command: "\\land", glyph: "∧", category: "logic" },
    { command: "\\lor", glyph: "∨", category: "logic" },
    { command: "\\in", glyph: "∈", category: "logic" },
    { command: "\\notin", glyph: "∉", category: "logic" },
    { command: "\\subset", glyph: "⊂", category: "logic" },
    { command: "\\subseteq", glyph: "⊆", category: "logic" },
    { command: "\\cup", glyph: "∪", category: "logic" },
    { command: "\\cap", glyph: "∩", category: "logic" },
    { command: "\\emptyset", glyph: "∅", category: "logic" },
  ];

  const CATEGORIES: { id: "all" | Category; labelKey: () => string }[] = [
    { id: "all", labelKey: () => t("symbolPicker.all") },
    { id: "greek", labelKey: () => t("symbolPicker.greek") },
    { id: "operators", labelKey: () => t("symbolPicker.operators") },
    { id: "relations", labelKey: () => t("symbolPicker.relations") },
    { id: "arrows", labelKey: () => t("symbolPicker.arrows") },
    { id: "logic", labelKey: () => t("symbolPicker.logic") },
  ];

  let {
    onclose,
    onselect,
  }: {
    onclose: () => void;
    onselect: (command: string) => void;
  } = $props();

  let query = $state("");
  let activeCat = $state<"all" | Category>("all");

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return CATALOG.filter((item) => {
      if (activeCat !== "all" && item.category !== activeCat) return false;
      if (!q) return true;
      return item.command.toLowerCase().includes(q) || item.glyph.includes(q);
    });
  });
</script>

<Dialog title={t("symbolPicker.title")} {onclose} wide>
  <div class="picker">
    <input type="search" class="search" placeholder={t("symbolPicker.search")} bind:value={query} />
    <div class="cats" role="tablist">
      {#each CATEGORIES as cat (cat.id)}
        <button
          type="button"
          role="tab"
          aria-selected={activeCat === cat.id}
          class="cat"
          class:active={activeCat === cat.id}
          onclick={() => (activeCat = cat.id)}
        >
          {cat.labelKey()}
        </button>
      {/each}
    </div>
    <div class="grid">
      {#each filtered as sym (sym.command)}
        <button
          type="button"
          class="cell"
          title={sym.command}
          onclick={() => onselect(sym.command)}
        >
          <span class="glyph">{sym.glyph}</span>
          <span class="cmd">{sym.command}</span>
        </button>
      {/each}
    </div>
  </div>
  {#snippet actions()}
    <Button onclick={onclose}>{t("cm.close")}</Button>
  {/snippet}
</Dialog>

<style>
  .picker {
    display: grid;
    gap: 10px;
    width: min(520px, 84vw);
  }

  .search {
    padding: 7px 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  .cats {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .cat {
    padding: 4px 9px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: var(--bg-subtle);
    color: var(--text-muted);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .cat.active {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--text);
    font-weight: 600;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(76px, 1fr));
    gap: 6px;
    max-height: 290px;
    overflow: auto;
    padding: 2px;
  }

  .cell {
    display: grid;
    justify-items: center;
    gap: 2px;
    padding: 8px 4px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--editor);
    color: var(--text);
    cursor: pointer;
  }

  .cell:hover {
    border-color: var(--accent);
    background: var(--accent-soft);
  }

  .glyph {
    font-size: 18px;
    line-height: 1.2;
  }

  .cmd {
    font-family: var(--mono);
    font-size: 10px;
    color: var(--text-muted);
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
