import { describe, expect, it } from "vitest";
import { findMathAt } from "./mathHover";

describe("findMathAt", () => {
  it("detects inline $...$ and \\(...\\) expressions", () => {
    const doc = "Energy is $E = mc^2$ and also \\(\\alpha + \\beta\\).";
    const first = findMathAt(doc, doc.indexOf("mc"));
    expect(first).toEqual({
      from: 10,
      to: 20,
      tex: "E = mc^2",
      displayMode: false,
    });

    const second = findMathAt(doc, doc.indexOf("\\beta"));
    expect(second?.tex).toBe("\\alpha + \\beta");
    expect(second?.displayMode).toBe(false);
  });

  it("detects display \\[...\\] and equation environments", () => {
    const doc =
      "\\[\n  \\int_0^1 x\\,dx\n\\]\n\\begin{equation}\n  a^2 + b^2 = c^2\n\\end{equation}";
    const first = findMathAt(doc, doc.indexOf("\\int"));
    expect(first?.displayMode).toBe(true);
    expect(first?.tex).toBe("\\int_0^1 x\\,dx");

    const second = findMathAt(doc, doc.indexOf("b^2"));
    expect(second?.displayMode).toBe(true);
    expect(second?.tex).toBe("a^2 + b^2 = c^2");
  });

  it("ignores prose and commented-out math", () => {
    const doc = "Plain prose % $x + y$\nNext line.";
    expect(findMathAt(doc, 3)).toBeNull();
    expect(findMathAt(doc, doc.indexOf("x + y"))).toBeNull();
  });
});
