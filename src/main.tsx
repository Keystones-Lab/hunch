import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import Dashboard from "./dashboard/Dashboard";
import SpotlightWindow from "./spotlight/SpotlightWindow";

// Both windows load this page; the label says which one this is.
const label = getCurrentWebviewWindow().label;
const Root = label === "spotlight" ? SpotlightWindow : Dashboard;

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Root />
  </React.StrictMode>,
);
