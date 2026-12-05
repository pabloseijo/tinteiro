import { describe, expect, it } from "vitest";
import { parseDeepLink } from "./deepLink";

describe("parseDeepLink", () => {
  it("parses join, vault, and template deep links", () => {
    const join = "tinteiro://join/https%3A%2F%2Fsync.example.org/room123#editor:secret";
    expect(parseDeepLink(join)).toEqual({ kind: "join", url: join });

    const vault = "tinteiro://vault/https%3A%2F%2Fsync.example.org/vault456#key789";
    expect(parseDeepLink(`  ${vault}  `)).toEqual({ kind: "vault", url: vault });

    expect(parseDeepLink("tinteiro://template/beamer")).toEqual({
      kind: "template",
      templateId: "beamer",
    });
    expect(parseDeepLink("tinteiro://template/cvpr?from=web")).toEqual({
      kind: "template",
      templateId: "cvpr",
    });
  });

  it("rejects non-tinteiro schemes, missing fragments, and traversal IDs", () => {
    expect(parseDeepLink("https://example.org/template/article")).toBeNull();
    expect(parseDeepLink("javascript:alert(1)")).toBeNull();
    expect(parseDeepLink("tinteiro://join/server/room-without-fragment")).toBeNull();
    expect(parseDeepLink("tinteiro://vault/server/vault-without-fragment")).toBeNull();
    expect(parseDeepLink("tinteiro://template/../etc/passwd")).toBeNull();
    expect(parseDeepLink("tinteiro://unknown/foo")).toBeNull();
  });
});
