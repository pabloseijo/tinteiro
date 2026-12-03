import { RangeSet, StateEffect, StateField, type Range, type Text } from "@codemirror/state";
import { GutterMarker, gutter } from "@codemirror/view";
import type { Diagnostic } from "../ipc/bindings/Diagnostic";
import type { Severity } from "../ipc/bindings/Severity";

const priority: Record<Severity, number> = { error: 0, warning: 1, info: 2 };
const symbols: Record<Severity, string> = { error: "!", warning: "▲", info: "i" };

class Marker extends GutterMarker {
  constructor(
    readonly severity: Severity,
    readonly messages: string,
  ) {
    super();
  }

  toDOM(): HTMLElement {
    const marker = document.createElement("span");
    marker.className = `compile-marker ${this.severity}`;
    marker.textContent = symbols[this.severity];
    marker.title = this.messages;
    marker.setAttribute("aria-label", this.messages);
    return marker;
  }
}

export const setCompileMarkers = StateEffect.define<RangeSet<GutterMarker>>();
const markers = StateField.define({
  create: () => RangeSet.empty as RangeSet<GutterMarker>,
  update(value, transaction) {
    for (const effect of transaction.effects) {
      if (effect.is(setCompileMarkers)) return effect.value;
    }
    return value.map(transaction.changes);
  },
});

export const compileGutter = [
  markers,
  gutter({ class: "cm-compile-gutter", markers: (view) => view.state.field(markers) }),
];

export function markersFor(doc: Text, diagnostics: Diagnostic[]): RangeSet<GutterMarker> {
  const groups = new Map<number, Diagnostic[]>();
  for (const item of diagnostics) {
    if (item.line === null || item.line < 1 || item.line > doc.lines) continue;
    const group = groups.get(item.line) ?? [];
    group.push(item);
    groups.set(item.line, group);
  }

  const ranges: Range<GutterMarker>[] = [];
  for (const [line, group] of groups) {
    const [first] = group.sort((a, b) => priority[a.severity] - priority[b.severity]);
    if (first) {
      ranges.push(
        new Marker(first.severity, group.map(({ message }) => message).join("\n")).range(
          doc.line(line).from,
        ),
      );
    }
  }
  return RangeSet.of(ranges, true);
}
