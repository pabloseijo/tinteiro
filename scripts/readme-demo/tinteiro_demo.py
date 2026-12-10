from manim import *

BG = "#1e1e2e"
PANEL = "#181825"
BORDER = "#45475a"
TEXT = "#cdd6f4"
MUTED = "#a6adc8"
FAINT = "#6c7086"
BLUE = "#89b4fa"
MAUVE = "#cba6f7"
GREEN = "#a6e3a1"
YELLOW = "#f9e2af"
TEAL = "#94e2d5"
PEACH = "#fab387"
MONO = "Consolas"
SANS = "Segoe UI"

config.background_color = BG


def code_line(s, color=TEXT, size=18):
    return Text(s, font=MONO, font_size=size, color=color)


class TinteiroDemo(Scene):
    def construct(self):
        # --- Title -----------------------------------------------------------------------
        title = Text("Tinteiro", font=SANS, weight=BOLD, font_size=72, color=BLUE)
        sub = Text("A fast, local-first LaTeX studio", font=SANS, font_size=26, color=TEXT)
        sub.next_to(title, DOWN, buff=0.35)
        bar = Line(LEFT * 1.6, RIGHT * 1.6, color=MAUVE, stroke_width=6).next_to(title, DOWN, buff=0.12)
        self.play(Write(title), run_time=1.0)
        self.play(Create(bar), FadeIn(sub, shift=UP * 0.2), run_time=0.8)
        self.wait(0.6)
        self.play(FadeOut(VGroup(title, sub, bar)), run_time=0.5)

        # --- Editor + PDF panes ------------------------------------------------------------
        editor = RoundedRectangle(corner_radius=0.15, width=6.2, height=4.6, fill_color=PANEL,
                                  fill_opacity=1, stroke_color=BORDER, stroke_width=2).shift(LEFT * 3.4 + DOWN * 0.2)
        pdf = RoundedRectangle(corner_radius=0.15, width=5.0, height=4.6, fill_color=PANEL,
                               fill_opacity=1, stroke_color=BORDER, stroke_width=2).shift(RIGHT * 3.9 + DOWN * 0.2)
        ed_tag = Text("main.tex", font=SANS, font_size=16, color=MUTED).move_to(editor.get_top() + DOWN * 0.3 + LEFT * 2.4)
        pdf_tag = Text("main.pdf", font=SANS, font_size=16, color=MUTED).move_to(pdf.get_top() + DOWN * 0.3 + LEFT * 1.7)
        heading = Text("1  Write", font=SANS, weight=BOLD, font_size=28, color=BLUE).to_edge(UP, buff=0.35)
        self.play(FadeIn(editor), FadeIn(pdf), FadeIn(ed_tag), FadeIn(pdf_tag), FadeIn(heading), run_time=0.6)

        lines = [
            (r"\documentclass{article}", MAUVE),
            (r"\usepackage{amsmath}", MAUVE),
            (r"\begin{document}", BLUE),
            (r"\section{Introduction}", MAUVE),
            (r"Euler's identity holds.", TEXT),
            (r"See \cite{knuth1984}.", TEAL),
            (r"\end{document}", BLUE),
        ]
        group = VGroup()
        for i, (s, col) in enumerate(lines):
            t = code_line(s, col, 17)
            t.move_to(editor.get_top() + DOWN * (0.95 + i * 0.42), aligned_edge=UP)
            t.align_to(editor.get_left() + RIGHT * 0.35, LEFT)
            group.add(t)
        for t in group:
            self.play(AddTextLetterByLetter(t, time_per_char=0.018), run_time=0.45)
        cursor = Rectangle(width=0.1, height=0.28, fill_color=YELLOW, fill_opacity=1, stroke_width=0)
        cursor.next_to(group[-1], RIGHT, buff=0.05)
        self.play(FadeIn(cursor), run_time=0.2)
        self.play(Indicate(cursor, color=YELLOW), run_time=0.5)

        # --- Compile ---------------------------------------------------------------------
        h2 = Text("2  Compile", font=SANS, weight=BOLD, font_size=28, color=GREEN).to_edge(UP, buff=0.35)
        self.play(Transform(heading, h2), run_time=0.4)
        track = RoundedRectangle(corner_radius=0.08, width=3.0, height=0.16, stroke_color=BORDER,
                                 fill_color=PANEL, fill_opacity=1).move_to(pdf.get_center())
        fill = RoundedRectangle(corner_radius=0.08, width=0.05, height=0.16, stroke_width=0,
                                fill_color=GREEN, fill_opacity=1).align_to(track, LEFT).align_to(track, UP)
        label = Text("Compiling...", font=SANS, font_size=18, color=MUTED).next_to(track, UP, buff=0.25)
        self.play(FadeIn(track), FadeIn(fill), FadeIn(label), run_time=0.3)
        self.play(fill.animate.stretch_to_fit_width(3.0).align_to(track, LEFT), run_time=0.9, rate_func=smooth)
        self.play(FadeOut(VGroup(track, fill, label)), run_time=0.3)

        page = RoundedRectangle(corner_radius=0.05, width=3.6, height=3.6, fill_color="#eff1f5",
                                fill_opacity=1, stroke_width=0).move_to(pdf.get_center() + DOWN * 0.25)
        p_title = Text("Introduction", font=SANS, weight=BOLD, font_size=22, color="#4c4f69").move_to(page.get_top() + DOWN * 0.5)
        p_eq = Text("e^{iπ} + 1 = 0", font=SANS, font_size=24, color="#4c4f69").move_to(page.get_center() + UP * 0.3)
        p_ref = Text("see [1]", font=SANS, font_size=18, color="#1e66f5").move_to(page.get_center() + DOWN * 0.5)
        stripes = VGroup(*[
            Line(page.get_left() + RIGHT * 0.4 + DOWN * (0.9 + 0.22 * k) , page.get_right() + LEFT * (0.4 + 0.3 * (k % 3)) + DOWN * (0.9 + 0.22 * k),
                 stroke_color="#bcc0cc", stroke_width=3)
            for k in range(3)
        ]).shift(DOWN * 0.15)
        self.play(FadeIn(page, shift=UP * 0.2), run_time=0.4)
        self.play(FadeIn(p_title), FadeIn(p_eq), FadeIn(p_ref), Create(stripes), run_time=0.5)

        # SyncTeX jump
        h3 = Text("3  SyncTeX jump", font=SANS, weight=BOLD, font_size=28, color=PEACH).to_edge(UP, buff=0.35)
        self.play(Transform(heading, h3), run_time=0.4)
        hl_pdf = SurroundingRectangle(p_eq, color=PEACH, buff=0.12, corner_radius=0.06)
        hl_src = SurroundingRectangle(group[4], color=PEACH, buff=0.08, corner_radius=0.06)
        arrow = CurvedArrow(hl_pdf.get_left(), hl_src.get_right(), angle=-TAU / 6, color=PEACH)
        self.play(Create(hl_pdf), run_time=0.3)
        self.play(Create(arrow), run_time=0.5)
        self.play(Create(hl_src), run_time=0.3)
        self.wait(0.4)
        self.play(FadeOut(VGroup(hl_pdf, hl_src, arrow)), run_time=0.3)

        # --- Collaboration -----------------------------------------------------------------
        h4 = Text("4  Share, end-to-end encrypted", font=SANS, weight=BOLD, font_size=28, color=MAUVE).to_edge(UP, buff=0.35)
        self.play(Transform(heading, h4), run_time=0.4)
        me = Rectangle(width=0.1, height=0.28, fill_color=BLUE, fill_opacity=1, stroke_width=0)
        me.next_to(group[3], RIGHT, buff=0.05)
        peer = Rectangle(width=0.1, height=0.28, fill_color=MAUVE, fill_opacity=1, stroke_width=0)
        peer.next_to(group[5], RIGHT, buff=0.05)
        peer_tag = Text("co-author", font=SANS, font_size=14, color=BG).move_to(peer.get_top() + UP * 0.2)
        peer_bg = SurroundingRectangle(peer_tag, color=MAUVE, fill_color=MAUVE, fill_opacity=1, buff=0.05, corner_radius=0.05)
        self.play(FadeOut(cursor), FadeIn(me), FadeIn(peer), FadeIn(peer_bg), FadeIn(peer_tag), run_time=0.4)
        lock_body = RoundedRectangle(corner_radius=0.05, width=0.42, height=0.32, fill_color=GREEN, fill_opacity=1, stroke_width=0)
        lock_arc = Arc(radius=0.14, start_angle=0, angle=PI, stroke_color=GREEN, stroke_width=4).next_to(lock_body, UP, buff=-0.02)
        lock = VGroup(lock_arc, lock_body).move_to(editor.get_bottom() + UP * 0.38 + LEFT * 2.6)
        enc = Text("Only ciphertext leaves your device", font=SANS, font_size=18, color=GREEN).next_to(lock, RIGHT, buff=0.2)
        self.play(FadeIn(lock, scale=0.6), FadeIn(enc), run_time=0.5)
        self.play(peer.animate.next_to(group[4], RIGHT, buff=0.05), peer_tag.animate.shift(UP * 0.42),
                  peer_bg.animate.shift(UP * 0.42), run_time=0.8)
        self.wait(0.8)
        everything = Group(*self.mobjects)
        self.play(FadeOut(everything), run_time=0.5)

        # --- Outro ---------------------------------------------------------------------------
        end1 = Text("No account. No cloud lock-in.", font=SANS, font_size=34, color=TEXT)
        end2 = Text("Download at github.com/pabloseijo/tinteiro", font=SANS, font_size=24, color=BLUE).next_to(end1, DOWN, buff=0.4)
        self.play(FadeIn(end1, shift=UP * 0.2), run_time=0.6)
        self.play(FadeIn(end2, shift=UP * 0.2), run_time=0.6)
        self.wait(1.2)
