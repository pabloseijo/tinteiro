import { RangeSetBuilder, StateEffect, StateField, type Extension } from "@codemirror/state";
import { Decoration, EditorView, WidgetType, type DecorationSet } from "@codemirror/view";
import type { CollabPeer } from "../ipc/bindings/CollabPeer";

export const setRemotePeers = StateEffect.define<CollabPeer[]>();

class RemoteCaretWidget extends WidgetType {
  constructor(
    readonly name: string,
    readonly color: string,
  ) {
    super();
  }

  eq(other: RemoteCaretWidget): boolean {
    return this.name === other.name && this.color === other.color;
  }

  toDOM(): HTMLElement {
    const wrap = document.createElement("span");
    wrap.className = "cm-collab-caret";
    wrap.style.borderLeftColor = this.color;
    const label = document.createElement("span");
    label.className = "cm-collab-label";
    label.style.backgroundColor = this.color;
    label.textContent = this.name;
    wrap.appendChild(label);
    return wrap;
  }
}

export function buildPeerDecorations(
  docLength: number,
  peers: readonly CollabPeer[],
): DecorationSet {
  const ranges: { from: number; to: number; deco: Decoration }[] = [];
  for (const peer of peers) {
    const head = Math.max(0, Math.min(docLength, peer.head));
    const anchor = Math.max(0, Math.min(docLength, peer.anchor));
    const from = Math.min(head, anchor);
    const to = Math.max(head, anchor);
    if (to > from) {
      ranges.push({
        from,
        to,
        deco: Decoration.mark({
          class: "cm-collab-selection",
          attributes: { style: `background-color: ${peer.color}33` },
        }),
      });
    }
    ranges.push({
      from: head,
      to: head,
      deco: Decoration.widget({
        widget: new RemoteCaretWidget(peer.display_name, peer.color),
        side: 1,
      }),
    });
  }
  ranges.sort((a, b) => a.from - b.from || a.to - b.to);
  const builder = new RangeSetBuilder<Decoration>();
  for (const item of ranges) {
    builder.add(item.from, item.to, item.deco);
  }
  return builder.finish();
}

const remotePeersField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(decorations, tr) {
    let next = decorations.map(tr.changes);
    for (const effect of tr.effects) {
      if (effect.is(setRemotePeers)) {
        next = buildPeerDecorations(tr.state.doc.length, effect.value);
      }
    }
    return next;
  },
  provide: (field) => EditorView.decorations.from(field),
});

export function collabCursorsExtension(): Extension {
  return [remotePeersField];
}
