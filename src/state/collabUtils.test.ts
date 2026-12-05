import { describe, expect, it } from "vitest";
import { canEditRole, parseInviteMeta, redactInviteUrl } from "./collabUtils";

describe("collab invite parsing and redaction", () => {
  const sample =
    "tinteiro://join/aHR0cDovLzEyNy4wLjAuMTo4Nzg3/room_42#editor:secretKeyBytes123:secretToken456";

  it("parses valid invite links and strips secrets in redacted form", () => {
    const parsed = parseInviteMeta(sample);
    expect(parsed).not.toBeNull();
    expect(parsed?.roomId).toBe("room_42");
    expect(parsed?.role).toBe("editor");
    expect(parsed?.redacted).not.toContain("secretKeyBytes123");
    expect(parsed?.redacted).not.toContain("secretToken456");
    expect(redactInviteUrl(sample)).toBe(parsed?.redacted);
  });

  it("rejects malformed or non-tinteiro links", () => {
    expect(parseInviteMeta("https://example.com/room#editor:a:b")).toBeNull();
    expect(parseInviteMeta("tinteiro://join/abc/room")).toBeNull();
    expect(parseInviteMeta("tinteiro://join/abc/../evil#editor:a:b")).toBeNull();
    expect(parseInviteMeta("tinteiro://join/abc/room#owner:a:b")).toBeNull();
  });

  it("checks write permissions by role", () => {
    expect(canEditRole(null)).toBe(true);
    expect(canEditRole("admin")).toBe(true);
    expect(canEditRole("editor")).toBe(true);
    expect(canEditRole("commenter")).toBe(false);
    expect(canEditRole("viewer")).toBe(false);
  });
});
