import { a as api } from "./router-DlEmHy6C.js";
import { t as Input, y as Button } from "./input-DYLvaF5Z.js";
import { t as Label } from "./label-RWqF8EY5.js";
import { useState } from "react";
import { Navigate } from "@tanstack/react-router";
import { jsx, jsxs } from "react/jsx-runtime";
import { useConvexAuth } from "convex/react";
import { useSignInWithUsernamePasskey } from "@convex-dev/auth/methods/username-passkey/react";
// src/routes/sign-in.tsx?tsr-split=component
function SignIn() {
	const { isAuthenticated } = useConvexAuth();
	const { signIn, pending, autofill } = useSignInWithUsernamePasskey(api.session);
	const [username, setUsername] = useState("");
	const [error, setError] = useState(null);
	if (isAuthenticated) return /* @__PURE__ */ jsx(Navigate, { to: "/library" });
	const shownError = error ?? autofill.lastError?.error ?? null;
	return /* @__PURE__ */ jsx("main", {
		className: "p-6 text-sm",
		children: /* @__PURE__ */ jsxs("form", {
			className: "flex max-w-xs flex-col gap-3",
			onSubmit: async (event) => {
				event.preventDefault();
				setError(null);
				const result = await signIn({ username });
				if (result.status !== "complete") setError(result.userError.error);
			},
			children: [
				/* @__PURE__ */ jsx("h1", {
					className: "font-medium",
					children: "Sign in"
				}),
				/* @__PURE__ */ jsx("p", { children: "A new username creates an account with a passkey. An existing username asks for its passkey." }),
				/* @__PURE__ */ jsx(Label, {
					htmlFor: "username",
					children: "Username"
				}),
				/* @__PURE__ */ jsx(Input, {
					id: "username",
					name: "username",
					value: username,
					onChange: (event) => setUsername(event.target.value),
					autoComplete: "username webauthn",
					required: true,
					disabled: pending
				}),
				shownError ? /* @__PURE__ */ jsx("p", {
					role: "alert",
					children: shownError
				}) : null,
				/* @__PURE__ */ jsx(Button, {
					type: "submit",
					disabled: pending,
					children: pending ? "Waiting for your passkey…" : "Continue with a passkey"
				})
			]
		})
	});
}
export { SignIn as component };
