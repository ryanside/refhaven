import { Link } from "@tanstack/react-router";
import { jsx, jsxs } from "react/jsx-runtime";
// src/routes/index.tsx?tsr-split=component
function Landing() {
	return /* @__PURE__ */ jsxs("main", {
		className: "flex flex-col gap-2 p-6 text-sm",
		children: [
			/* @__PURE__ */ jsx("h1", {
				className: "font-medium",
				children: "refhaven"
			}),
			/* @__PURE__ */ jsx("p", { children: "A reference library you can view as a gallery or a canvas." }),
			/* @__PURE__ */ jsx(Link, {
				to: "/library",
				className: "underline",
				children: "Open your library"
			})
		]
	});
}
export { Landing as component };
