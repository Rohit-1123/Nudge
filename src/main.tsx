import { getCurrentWindow } from "@tauri-apps/api/window";
import { lazy, StrictMode, Suspense } from "react";
import { createRoot } from "react-dom/client";
import "./app.css";
import { connect } from "./lib/store";

const WINDOWS = {
  main: lazy(() => import("./windows/Main")),
  companion: lazy(() => import("./windows/Companion")),
  overlay: lazy(() => import("./windows/Overlay")),
};

const label = getCurrentWindow().label as keyof typeof WINDOWS;
document.documentElement.dataset.window = label;
const View = WINDOWS[label];
const root = createRoot(document.getElementById("root")!);

connect().then(
  () =>
    root.render(
      <StrictMode>
        <Suspense>
          <View />
        </Suspense>
      </StrictMode>,
    ),
  (e) => root.render(<p className="p-8">Nudge could not load its data. {String(e)}</p>),
);
