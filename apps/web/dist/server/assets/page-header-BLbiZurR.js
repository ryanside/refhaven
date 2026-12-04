import { f as SidebarTrigger } from "./sidebar-C_ldYoVD.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/page-header.tsx
/** The bar at the top of a page: the sidebar's toggle, the page's title, and its own controls. */
function PageHeader({ title, children }) {
	return /* @__PURE__ */ jsxs("header", {
		className: "flex items-center gap-4 border-b p-3",
		children: [
			/* @__PURE__ */ jsx(SidebarTrigger, {}),
			/* @__PURE__ */ jsx("h1", {
				className: "font-medium",
				children: title
			}),
			children
		]
	});
}
export { PageHeader as t };
