import { t as refs } from "./refs-bxeMkS45.js";
import { y as Button } from "./input-DYLvaF5Z.js";
import { a as SaveImages, i as CanvasView, n as GalleryFilters, o as NativeSelect, r as isFiltered, s as NativeSelectOption, t as FilteredGallery } from "./filters-CyTeRi38.js";
import { n as Gallery, r as galleryPage } from "./gallery-BGajmXWJ.js";
import { t as PageHeader } from "./page-header-BLbiZurR.js";
import { t as ViewLinks } from "./view-gxbFlhiH.js";
import { i as Route } from "./router-DlEmHy6C.js";
import { Fragment, jsx, jsxs } from "react/jsx-runtime";
import { QueryResult, useMutation, usePaginatedQuery, useQuery } from "@confect/react";
// src/routes/_app/library.tsx?tsr-split=component
function Library() {
	const { view = "gallery" } = Route.useSearch();
	return /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx(PageHeader, {
		title: "Library",
		children: /* @__PURE__ */ jsx(ViewLinks, {})
	}), view === "canvas" ? /* @__PURE__ */ jsx(CanvasView, {}) : /* @__PURE__ */ jsx(LibraryGallery, {})] });
}
function LibraryGallery() {
	const { view: _, ...filters } = Route.useSearch();
	const collections = useQuery(refs.public.collections.list, {});
	const addRefs = useMutation(refs.public.collections.addRefs);
	const remove = useMutation(refs.public.library.remove);
	const owned = QueryResult.isSuccess(collections) ? collections.value : [];
	const action = (refId) => /* @__PURE__ */ jsxs(Fragment, { children: [owned.length === 0 ? null : /* @__PURE__ */ jsxs(NativeSelect, {
		"aria-label": "Add to collection",
		value: "",
		onChange: (event) => void addRefs({
			collectionId: event.currentTarget.value,
			refIds: [refId]
		}),
		children: [/* @__PURE__ */ jsx(NativeSelectOption, {
			value: "",
			disabled: true,
			children: "Add to collection"
		}), owned.map(({ collectionId, name }) => /* @__PURE__ */ jsx(NativeSelectOption, {
			value: collectionId,
			children: name
		}, collectionId))]
	}), /* @__PURE__ */ jsx(Button, {
		variant: "outline",
		size: "sm",
		className: "self-start",
		onClick: () => void remove({ refIds: [refId] }),
		children: "Delete"
	})] });
	return /* @__PURE__ */ jsxs("div", {
		className: "flex flex-col gap-4 p-6",
		children: [
			/* @__PURE__ */ jsx(SaveImages, {}),
			/* @__PURE__ */ jsx(GalleryFilters, { ...filters }),
			isFiltered(filters) ? /* @__PURE__ */ jsx(FilteredGallery, {
				filters,
				action
			}) : /* @__PURE__ */ jsx(WholeLibrary, { action })
		]
	});
}
function WholeLibrary({ action }) {
	const items = usePaginatedQuery(refs.public.library.list, {}, galleryPage);
	return /* @__PURE__ */ jsx(Gallery, {
		items,
		action
	});
}
export { Library as component };
