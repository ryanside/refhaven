import { o as CollectionName } from "./refs-bxeMkS45.js";
import { t as Input, y as Button } from "./input-DYLvaF5Z.js";
import { t as Label } from "./label-RWqF8EY5.js";
import { useId, useState } from "react";
import { jsx, jsxs } from "react/jsx-runtime";
import * as Schema from "effect/Schema";
// src/collections/name-form.tsx
var isName = Schema.is(CollectionName);
/** A collection's name, trimmed before it is sent. `save` resolves to an error tag or null. */
function NameForm({ label, submit, initialName = "", save }) {
	const id = useId();
	const [name, setName] = useState(initialName);
	const [error, setError] = useState(null);
	const trimmed = name.trim();
	return /* @__PURE__ */ jsxs("form", {
		className: "flex max-w-sm flex-col gap-2",
		onSubmit: async (event) => {
			event.preventDefault();
			const failure = await save(trimmed);
			setError(failure);
			if (failure === null) setName(initialName === "" ? "" : trimmed);
		},
		children: [
			/* @__PURE__ */ jsx(Label, {
				htmlFor: id,
				children: label
			}),
			/* @__PURE__ */ jsxs("div", {
				className: "flex gap-2",
				children: [/* @__PURE__ */ jsx(Input, {
					id,
					value: name,
					onChange: (event) => setName(event.currentTarget.value)
				}), /* @__PURE__ */ jsx(Button, {
					type: "submit",
					disabled: !isName(trimmed),
					children: submit
				})]
			}),
			error ? /* @__PURE__ */ jsx("p", {
				role: "alert",
				children: error
			}) : null
		]
	});
}
export { NameForm as t };
