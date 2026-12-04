import { I as TagName, P as SearchQuery } from "./refs-bxeMkS45.js";
import { Link, useSearch } from "@tanstack/react-router";
import { jsx } from "react/jsx-runtime";
import * as Schema from "effect/Schema";
import * as Option from "effect/Option";
// src/view.tsx
var decoded = (schema, value) => Option.getOrUndefined(Schema.decodeUnknownOption(schema)(value === null || typeof value === "number" || typeof value === "boolean" ? String(value) : value));
/**
* Reads a gallery page's search parameters. A page with no valid `view` is the gallery. A search
* text or a tag that the server would refuse is left out. A tag is put in its normal form, so
* `?tag=Mood` filters by `mood`.
*/
var validateGallerySearch = (search) => {
	const q = decoded(SearchQuery, search.q);
	const tag = decoded(TagName, search.tag);
	return {
		...search.view === "canvas" || search.view === "gallery" ? { view: search.view } : {},
		...q === void 0 ? {} : { q },
		...tag === void 0 ? {} : { tag }
	};
};
var views = [{
	view: "gallery",
	label: "Gallery"
}, {
	view: "canvas",
	label: "Canvas"
}];
/** Switches the current page between its gallery and its canvas, and marks the one it shows. */
function ViewLinks() {
	const current = useSearch({
		strict: false,
		select: (search) => search.view ?? "gallery"
	});
	return /* @__PURE__ */ jsx("nav", {
		className: "flex gap-3",
		children: views.map(({ view, label }) => /* @__PURE__ */ jsx(Link, {
			to: ".",
			search: { view },
			"aria-current": view === current ? "page" : void 0,
			className: view === current ? "font-medium" : "underline",
			children: label
		}, view))
	});
}
export { validateGallerySearch as n, ViewLinks as t };
