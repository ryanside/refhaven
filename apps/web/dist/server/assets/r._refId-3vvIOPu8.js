import { t as NotFound } from "./r._refId-DgBPCDxu.js";
import "./refs-bxeMkS45.js";
import { ErrorComponent } from "@tanstack/react-router";
import { jsx } from "react/jsx-runtime";
// src/routes/_app/r.$refId.tsx?tsr-split=errorComponent
/** An empty field clears the value, which the server takes as null. */
/** It keeps the title bar, which is the way to the sidebar. */
/** One field of the image, saved on its own submit. `save` resolves to an error tag or null. */
var SplitErrorComponent = ({ error }) => error instanceof Error && error.message.includes("ArgumentValidationError") ? /* @__PURE__ */ jsx(NotFound, {}) : /* @__PURE__ */ jsx(ErrorComponent, { error });
export { SplitErrorComponent as errorComponent };
