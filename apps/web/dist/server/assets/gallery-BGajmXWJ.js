import { y as Button } from "./input-DYLvaF5Z.js";
import { n as useRefUrls } from "./use-ref-urls-Bho6LXsa.js";
import { useMemo, useState } from "react";
import { Link } from "@tanstack/react-router";
import { Fragment, jsx, jsxs } from "react/jsx-runtime";
import { PaginatedQueryResult } from "@confect/react";
import { thumbHashToDataURL } from "thumbhash";
// src/library/gallery.tsx
var pageSize = 60;
var galleryPage = { initialNumItems: pageSize };
/** Images as a grid of cards, each linking to its page. */
function Cards({ items, action }) {
	const refIds = useMemo(() => items.map((item) => item.refId), [items]);
	const urls = useRefUrls(refIds, "thumbnail");
	return /* @__PURE__ */ jsx("ul", {
		className: "grid grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] gap-3",
		children: items.map((item) => /* @__PURE__ */ jsxs("li", {
			"data-ref-id": item.refId,
			className: "flex flex-col gap-1",
			children: [
				/* @__PURE__ */ jsx(Link, {
					to: "/r/$refId",
					params: { refId: item.refId },
					children: /* @__PURE__ */ jsx(Thumbnail, {
						item,
						url: urls.get(item.refId)?.url
					})
				}),
				/* @__PURE__ */ jsx("p", {
					className: "truncate",
					children: item.fileName
				}),
				action(item.refId)
			]
		}, item.refId))
	});
}
/** A set of Refs, loaded a page at a time. */
function Gallery({ items, action, empty = "Nothing saved yet." }) {
	return /* @__PURE__ */ jsxs(Fragment, { children: [
		/* @__PURE__ */ jsx(Cards, {
			items: items.results,
			action
		}),
		PaginatedQueryResult.isLoading(items) ? /* @__PURE__ */ jsx("p", { children: "Loading…" }) : null,
		PaginatedQueryResult.isFailure(items) ? /* @__PURE__ */ jsx("p", {
			role: "alert",
			children: items.error._tag
		}) : null,
		PaginatedQueryResult.isExhausted(items) && items.results.length === 0 ? /* @__PURE__ */ jsx("p", { children: empty }) : null,
		PaginatedQueryResult.isCanLoadMore(items) ? /* @__PURE__ */ jsx(Button, {
			variant: "outline",
			className: "self-start",
			onClick: () => items.loadMore(pageSize),
			children: "Load more"
		}) : null
	] });
}
function Thumbnail({ item, url }) {
	const [loaded, setLoaded] = useState(false);
	const placeholder = useMemo(() => item.thumbHash === null ? void 0 : `url(${thumbHashToDataURL(Uint8Array.from(atob(item.thumbHash), (c) => c.charCodeAt(0)))})`, [item.thumbHash]);
	return /* @__PURE__ */ jsx("img", {
		crossOrigin: "anonymous",
		src: url,
		alt: item.fileName,
		width: item.width,
		height: item.height,
		onLoad: () => setLoaded(true),
		style: loaded ? void 0 : {
			backgroundImage: placeholder,
			backgroundSize: "100% 100%"
		},
		className: "h-auto w-full"
	});
}
export { Gallery as n, galleryPage as r, Cards as t };
