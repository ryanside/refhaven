import { t as refs } from "./refs-bxeMkS45.js";
import { y as Button } from "./input-DYLvaF5Z.js";
import { a as SaveImages, i as CanvasView, n as GalleryFilters, r as isFiltered, t as FilteredGallery } from "./filters-CyTeRi38.js";
import { t as NameForm } from "./name-form-Co4ED7Qe.js";
import { n as Gallery, r as galleryPage } from "./gallery-BGajmXWJ.js";
import { t as PageHeader } from "./page-header-BLbiZurR.js";
import { t as ViewLinks } from "./view-gxbFlhiH.js";
import { r as Route } from "./router-DlEmHy6C.js";
import { Fragment, jsx, jsxs } from "react/jsx-runtime";
import { QueryResult, useMutation, usePaginatedQuery, useQuery } from "@confect/react";
import * as Result from "effect/Result";
// src/routes/_app/c.$collectionId.tsx?tsr-split=component
function CollectionPage() {
	const collectionId = Route.useParams().collectionId;
	const collections = useQuery(refs.public.collections.list, {});
	if (!QueryResult.isSuccess(collections)) return /* @__PURE__ */ jsx(Outside, {
		title: "Collection",
		children: "Loading…"
	});
	const collection = collections.value.find((owned) => owned.collectionId === collectionId);
	if (!collection) return /* @__PURE__ */ jsx(Outside, {
		title: "Collection",
		children: "Collection not found."
	});
	return /* @__PURE__ */ jsx(Collection, {
		collectionId,
		name: collection.name
	}, collectionId);
}
/** A page with no collection to show. It keeps the title bar, which is the way to the sidebar. */
function Outside({ title, children }) {
	return /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx(PageHeader, { title }), /* @__PURE__ */ jsx("p", {
		className: "p-6",
		children
	})] });
}
function Collection({ collectionId, name }) {
	const { view = "gallery" } = Route.useSearch();
	return /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx(PageHeader, {
		title: name,
		children: /* @__PURE__ */ jsx(ViewLinks, {})
	}), view === "canvas" ? /* @__PURE__ */ jsx(CanvasView, { collectionId }) : /* @__PURE__ */ jsx(CollectionGallery, {
		collectionId,
		name
	})] });
}
function CollectionGallery({ collectionId, name }) {
	const { view: _, ...filters } = Route.useSearch();
	const rename = useMutation(refs.public.collections.rename);
	const removeRefs = useMutation(refs.public.collections.removeRefs);
	const action = (refId) => /* @__PURE__ */ jsx(Button, {
		variant: "outline",
		size: "sm",
		className: "self-start",
		onClick: () => void removeRefs({
			collectionId,
			refIds: [refId]
		}),
		children: "Remove from collection"
	});
	return /* @__PURE__ */ jsxs("div", {
		className: "flex flex-col gap-4 p-6",
		children: [
			/* @__PURE__ */ jsx(NameForm, {
				label: "Collection name",
				submit: "Rename",
				initialName: name,
				save: async (newName) => {
					const renamed = await rename({
						collectionId,
						name: newName
					});
					return Result.isFailure(renamed) ? renamed.failure._tag : null;
				}
			}),
			/* @__PURE__ */ jsx(SaveImages, { collectionId }),
			/* @__PURE__ */ jsx(GalleryFilters, { ...filters }),
			isFiltered(filters) ? /* @__PURE__ */ jsx(FilteredGallery, {
				filters,
				collectionId,
				action
			}) : /* @__PURE__ */ jsx(Members, {
				collectionId,
				action
			})
		]
	});
}
function Members({ collectionId, action }) {
	const items = usePaginatedQuery(refs.public.collections.refs, { collectionId }, galleryPage);
	return /* @__PURE__ */ jsx(Gallery, {
		items,
		action
	});
}
export { CollectionPage as component };
