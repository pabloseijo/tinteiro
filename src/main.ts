import { mount } from "svelte";
import App from "./App.svelte";
import { followSystemTheme } from "./state/theme";
import "katex/dist/katex.min.css";
import "./styles/tokens.css";
import "./styles/base.css";

const target = document.getElementById("app");
if (!target) throw new Error("missing #app mount point");

followSystemTheme();
mount(App, { target });
