import { t as refs } from "./refs-bxeMkS45.js";
import { y as Button } from "./input-DYLvaF5Z.js";
import { n as Gallery, r as galleryPage } from "./gallery-BGajmXWJ.js";
import { t as PageHeader } from "./page-header-BLbiZurR.js";
import { Fragment, jsx, jsxs } from "react/jsx-runtime";
import { useMutation, usePaginatedQuery } from "@confect/react";
// ../../packages/backend/confect/trash.ts
var day = 864e5;
var trashMs = 30 * day;
/** The whole days, rounded up, before an image deleted at `deletedAt` is deleted for good. */
var daysLeft = (deletedAt, now) => Math.max(0, Math.ceil((deletedAt + trashMs - now) / day));
// src/routes/_app/trash.tsx?tsr-split=component
function Trash() {
	const items = usePaginatedQuery(refs.public.library.trash, {}, galleryPage);
	const restore = useMutation(refs.public.library.restore);
	const deletedAt = new Map(items.results.map((item) => [item.refId, item.deletedAt]));
	return /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx(PageHeader, { title: "Trash" }), /* @__PURE__ */ jsxs("div", {
		className: "flex flex-col gap-4 p-6",
		children: [/* @__PURE__ */ jsxs("p", { children: [
			"Images in the trash are deleted for good ",
			30,
			" days after they were deleted."
		] }), /* @__PURE__ */ jsx(Gallery, {
			items,
			empty: "The trash is empty.",
			action: (refId) => /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx(DaysLeft, { deletedAt: deletedAt.get(refId) }), /* @__PURE__ */ jsx(Button, {
				variant: "outline",
				size: "sm",
				className: "self-start",
				onClick: () => void restore({ refIds: [refId] }),
				children: "Restore"
			})] })
		})]
	})] });
}
function DaysLeft({ deletedAt }) {
	const days = daysLeft(deletedAt, Date.now());
	return /* @__PURE__ */ jsx("p", { children: days === 1 ? "1 day left" : `${days} days left` });
}
export { Trash as component };
