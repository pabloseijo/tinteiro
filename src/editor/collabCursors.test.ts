import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { buildPeerDecorations, collabCursorsExtension, setRemotePeers } from "./collabCursors";

describe("remote collab cursor decorations", () => {
  it("clamps remote positions safely to document bounds and renders selection + caret", () => {
    const state = EditorState.create({
      doc: "Hello world",
      extensions: [collabCursorsExtension()],
    });
    const decos = buildPeerDecorations(state.doc.length, [
      {
        peer_id: "p1",
        display_name: "Ana",
        color: "#1e66f5",
        file: "main.tex",
        head: 999,
        anchor: 2,
      },
    ]);
    let count = 0;
    decos.between(0, state.doc.length, () => {
      count++;
    });
    // One selection mark (2..11) + one caret widget (11..11).
    expect(count).toBe(2);

    const updated = state.update({
      effects: setRemotePeers.of([
        {
          peer_id: "p2",
          display_name: "Pablo",
          color: "#40a02b",
          file: "main.tex",
          head: 5,
          anchor: 5,
        },
      ]),
    });
    expect(updated.state.doc.toString()).toBe("Hello world");
  });
});
