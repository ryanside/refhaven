import { t as NotFound } from "./r._refId-DgBPCDxu.js";
import { F as SourceUrl, I as TagName, M as FileName, N as Note, t as refs } from "./refs-bxeMkS45.js";
import { b as cn, t as Input, y as Button } from "./input-DYLvaF5Z.js";
import { t as Label } from "./label-RWqF8EY5.js";
import { n as useRefUrls } from "./use-ref-urls-Bho6LXsa.js";
import { t as PageHeader } from "./page-header-BLbiZurR.js";
import { n as Route } from "./router-DlEmHy6C.js";
import { useId, useMemo, useState } from "react";
import { Link } from "@tanstack/react-router";
import { Fragment, jsx, jsxs } from "react/jsx-runtime";
import * as Schema from "effect/Schema";
import * as Option from "effect/Option";
import { QueryResult, useMutation, useQuery } from "@confect/react";
import * as Result from "effect/Result";
// ../../packages/ui/src/components/textarea.tsx
function Textarea({ className, ...props }) {
	return /* @__PURE__ */ jsx("textarea", {
		"data-slot": "textarea",
		className: cn("flex field-sizing-content min-h-16 w-full resize-none rounded-2xl border border-transparent bg-input/50 px-3 py-3 text-base transition-[color,box-shadow,background-color] outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/30 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 md:text-sm dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40", className),
		...props
	});
}
// src/routes/_app/r.$refId.tsx?tsr-split=component
var parseWith = (schema) => (raw) => Schema.decodeUnknownOption(schema)(raw);
/** An empty field clears the value, which the server takes as null. */
var parseClearable = (schema) => (raw) => raw.trim() === "" ? Option.some(null) : parseWith(schema)(raw);
var failureTag = (result) => Result.isFailure(result) ? result.failure._tag : null;
/** It keeps the title bar, which is the way to the sidebar. */
function RefPage() {
	const refId = Route.useParams().refId;
	return QueryResult.match(useQuery(refs.public.ref.get, { refId }), {
		onLoading: () => /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx(PageHeader, { title: "Image" }), /* @__PURE__ */ jsx("p", {
			className: "p-6",
			children: "Loading…"
		})] }),
		onFailure: () => /* @__PURE__ */ jsx(NotFound, {}),
		onSuccess: (details) => /* @__PURE__ */ jsx(RefDetails, {
			refId,
			details
		}, refId)
	});
}
function RefDetails({ refId, details }) {
	const refIds = useMemo(() => [refId], [refId]);
	const display = useRefUrls(refIds, "display").get(refId)?.url;
	const original = useRefUrls(refIds, "original").get(refId)?.url;
	const update = useMutation(refs.public.ref.update);
	const remove = useMutation(refs.public.library.remove);
	const restore = useMutation(refs.public.library.restore);
	const trashed = details.deletedAt !== null;
	return /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx(PageHeader, { title: details.fileName }), /* @__PURE__ */ jsxs("div", {
		className: "flex flex-col gap-4 p-6",
		children: [
			/* @__PURE__ */ jsx("img", {
				crossOrigin: "anonymous",
				src: display,
				alt: details.fileName,
				width: details.width,
				height: details.height,
				className: "h-auto max-h-[70svh] w-auto max-w-full self-start object-contain"
			}),
			original ? /* @__PURE__ */ jsx("a", {
				href: original,
				target: "_blank",
				rel: "noreferrer noopener",
				className: "underline",
				children: "Open the original"
			}) : null,
			/* @__PURE__ */ jsxs("dl", { children: [
				/* @__PURE__ */ jsx("dt", { children: "Size" }),
				/* @__PURE__ */ jsxs("dd", { children: [
					details.width,
					" × ",
					details.height,
					" px, ",
					Math.ceil(details.byteSize / 1024),
					" KB"
				] }),
				/* @__PURE__ */ jsx("dt", { children: "Type" }),
				/* @__PURE__ */ jsx("dd", { children: details.mimeType }),
				/* @__PURE__ */ jsx("dt", { children: "Saved" }),
				/* @__PURE__ */ jsx("dd", { children: new Date(details.savedAt).toLocaleString() })
			] }),
			trashed ? /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx("p", { children: "This image is in the trash." }), /* @__PURE__ */ jsx(Button, {
				variant: "outline",
				size: "sm",
				className: "self-start",
				onClick: () => void restore({ refIds }),
				children: "Restore"
			})] }) : /* @__PURE__ */ jsx(Button, {
				variant: "outline",
				size: "sm",
				className: "self-start",
				onClick: () => void remove({ refIds }),
				children: "Delete"
			}),
			/* @__PURE__ */ jsxs("fieldset", {
				disabled: trashed,
				className: "flex flex-col gap-4",
				children: [
					/* @__PURE__ */ jsx(FieldForm, {
						label: "Name",
						initial: details.fileName,
						parse: parseWith(FileName),
						refusal: "A name is 1 to 255 characters.",
						save: async (fileName) => failureTag(await update({
							refId,
							fileName
						}))
					}, `name ${details.fileName}`),
					/* @__PURE__ */ jsx(FieldForm, {
						label: "Note",
						initial: details.note ?? "",
						parse: parseClearable(Note),
						multiline: true,
						refusal: "A note is at most 10,000 characters.",
						save: async (note) => failureTag(await update({
							refId,
							note
						}))
					}, `note ${JSON.stringify(details.note)}`),
					/* @__PURE__ */ jsxs("section", {
						className: "flex flex-col gap-2",
						children: [details.sourceUrl ? /* @__PURE__ */ jsx("a", {
							href: details.sourceUrl,
							target: "_blank",
							rel: "noreferrer noopener",
							className: "underline",
							"data-testid": "source",
							children: details.sourceUrl
						}) : null, /* @__PURE__ */ jsx(FieldForm, {
							label: "Source",
							initial: details.sourceUrl ?? "",
							parse: parseClearable(SourceUrl),
							refusal: "A source is an http or https link of at most 2,048 characters.",
							save: async (sourceUrl) => failureTag(await update({
								refId,
								sourceUrl
							}))
						}, `source ${JSON.stringify(details.sourceUrl)}`)]
					}),
					/* @__PURE__ */ jsx(Tags, {
						refId,
						tags: details.tags
					})
				]
			}),
			/* @__PURE__ */ jsxs("section", {
				className: "flex flex-col gap-2",
				children: [
					/* @__PURE__ */ jsx("h2", {
						className: "font-medium",
						children: "Collections"
					}),
					details.collections.length === 0 ? /* @__PURE__ */ jsx("p", { children: "This image is in no collection." }) : null,
					/* @__PURE__ */ jsx("ul", { children: details.collections.map(({ collectionId, name }) => /* @__PURE__ */ jsx("li", { children: /* @__PURE__ */ jsx(Link, {
						to: "/c/$collectionId",
						params: { collectionId },
						"data-collection-id": collectionId,
						className: "underline",
						children: name
					}) }, collectionId)) })
				]
			})
		]
	})] });
}
/** One field of the image, saved on its own submit. `save` resolves to an error tag or null. */
function FieldForm({ label, initial, parse, refusal, multiline = false, save }) {
	const id = useId();
	const [value, setValue] = useState(initial);
	const [error, setError] = useState(null);
	return /* @__PURE__ */ jsxs("form", {
		className: "flex max-w-xl flex-col gap-2",
		onSubmit: async (event) => {
			event.preventDefault();
			const decoded = parse(value);
			setError(Option.isSome(decoded) ? await save(decoded.value) : refusal);
		},
		children: [
			/* @__PURE__ */ jsx(Label, {
				htmlFor: id,
				children: label
			}),
			/* @__PURE__ */ jsx(multiline ? Textarea : Input, {
				id,
				value,
				onChange: (event) => setValue(event.currentTarget.value)
			}),
			/* @__PURE__ */ jsxs(Button, {
				type: "submit",
				variant: "outline",
				size: "sm",
				className: "self-start",
				children: ["Save ", label.toLowerCase()]
			}),
			error ? /* @__PURE__ */ jsx("p", {
				role: "alert",
				children: error
			}) : null
		]
	});
}
function Tags({ refId, tags }) {
	const id = useId();
	const [name, setName] = useState("");
	const [error, setError] = useState(null);
	const known = useQuery(refs.public.ref.tags, {});
	const addTags = useMutation(refs.public.ref.addTags);
	const removeTags = useMutation(refs.public.ref.removeTags);
	return /* @__PURE__ */ jsxs("section", {
		className: "flex flex-col gap-2",
		children: [
			/* @__PURE__ */ jsx("h2", {
				className: "font-medium",
				children: "Tags"
			}),
			/* @__PURE__ */ jsx("ul", {
				className: "flex flex-col gap-1",
				children: tags.map((tag) => /* @__PURE__ */ jsxs("li", {
					"data-tag": tag,
					className: "flex items-center gap-2",
					children: [/* @__PURE__ */ jsx(Link, {
						to: "/library",
						search: { tag },
						className: "underline",
						children: tag
					}), /* @__PURE__ */ jsx(Button, {
						variant: "outline",
						size: "sm",
						"aria-label": `Remove the tag ${tag}`,
						onClick: async () => setError(failureTag(await removeTags({
							refId,
							names: [tag]
						}))),
						children: "Remove"
					})]
				}, tag))
			}),
			/* @__PURE__ */ jsxs("form", {
				className: "flex max-w-sm flex-col gap-2",
				onSubmit: async (event) => {
					event.preventDefault();
					const decoded = parseWith(TagName)(name);
					if (Option.isNone(decoded)) {
						setError("A tag is 1 to 50 characters.");
						return;
					}
					const failure = failureTag(await addTags({
						refId,
						names: [decoded.value]
					}));
					setError(failure);
					if (failure === null) setName("");
				},
				children: [
					/* @__PURE__ */ jsx(Label, {
						htmlFor: id,
						children: "Add a tag"
					}),
					/* @__PURE__ */ jsxs("div", {
						className: "flex gap-2",
						children: [/* @__PURE__ */ jsx(Input, {
							id,
							list: `${id}-known`,
							value: name,
							onChange: (event) => setName(event.currentTarget.value)
						}), /* @__PURE__ */ jsx(Button, {
							type: "submit",
							children: "Add"
						})]
					}),
					/* @__PURE__ */ jsx("datalist", {
						id: `${id}-known`,
						children: (QueryResult.isSuccess(known) ? known.value : []).map((tag) => /* @__PURE__ */ jsx("option", { value: tag }, tag))
					}),
					error ? /* @__PURE__ */ jsx("p", {
						role: "alert",
						children: error
					}) : null
				]
			})
		]
	});
}
export { RefPage as component };
