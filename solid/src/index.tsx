import { render } from "@solidjs/web";
import { App } from "./App";
import { state } from "./state";
import type { Issue } from "./types";
import "./styles.css";

render(() => <App />, document.getElementById("root")!);

// The data is loaded from the same static server as the page; the first
// paint is the shell, the list fills in when the JSON has parsed.
fetch("data/issues.json").then((r) => r.json()).then((rows: Issue[]) => state.load(rows));
