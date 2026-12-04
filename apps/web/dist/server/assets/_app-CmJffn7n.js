import { t as refs } from "./refs-bxeMkS45.js";
import { y as Button } from "./input-DYLvaF5Z.js";
import { a as SidebarGroupLabel, c as SidebarMenu, d as SidebarProvider, i as SidebarGroup, l as SidebarMenuButton, n as SidebarContent, o as SidebarHeader, p as useSidebar, r as SidebarFooter, s as SidebarInset, t as Sidebar, u as SidebarMenuItem } from "./sidebar-C_ldYoVD.js";
import { t as NameForm } from "./name-form-Co4ED7Qe.js";
import { useEffect } from "react";
import { Link, Navigate, Outlet, useLocation } from "@tanstack/react-router";
import { jsx, jsxs } from "react/jsx-runtime";
import { useAuthActions } from "@convex-dev/auth/react";
import { QueryResult, useMutation, useQuery } from "@confect/react";
import { useConvexAuth } from "convex/react";
import * as Result from "effect/Result";
// src/routes/_app.tsx?tsr-split=component
/**
* A browser opens a dropped file and leaves the app, unless the page cancels the drag. A page that
* saves dropped files cancels it first, on `document`. This refuses the drag everywhere else.
*/
function useRefuseStrayFileDrops() {
	useEffect(() => {
		const refuse = (event) => {
			if (event.defaultPrevented || !event.dataTransfer?.types.includes("Files")) return;
			event.preventDefault();
			event.dataTransfer.dropEffect = "none";
		};
		window.addEventListener("dragover", refuse);
		window.addEventListener("drop", refuse);
		return () => {
			window.removeEventListener("dragover", refuse);
			window.removeEventListener("drop", refuse);
		};
	}, []);
}
/** The way to every page: the library, the trash, and each collection. */
function AppSidebar() {
	const { pathname } = useLocation();
	const { signOut } = useAuthActions();
	const { setOpenMobile } = useSidebar();
	const close = () => setOpenMobile(false);
	const collections = useQuery(refs.public.collections.list, {});
	const create = useMutation(refs.public.collections.create);
	const owned = QueryResult.isSuccess(collections) ? collections.value : [];
	return /* @__PURE__ */ jsxs(Sidebar, { children: [
		/* @__PURE__ */ jsx(SidebarHeader, { children: /* @__PURE__ */ jsx(SidebarMenu, { children: /* @__PURE__ */ jsx(SidebarMenuItem, { children: /* @__PURE__ */ jsx(SidebarMenuButton, {
			render: /* @__PURE__ */ jsx(Link, {
				to: "/library",
				onClick: close
			}),
			children: "refhaven"
		}) }) }) }),
		/* @__PURE__ */ jsxs(SidebarContent, { children: [/* @__PURE__ */ jsx(SidebarGroup, { children: /* @__PURE__ */ jsxs(SidebarMenu, { children: [/* @__PURE__ */ jsx(SidebarMenuItem, { children: /* @__PURE__ */ jsx(SidebarMenuButton, {
			isActive: pathname === "/library",
			render: /* @__PURE__ */ jsx(Link, {
				to: "/library",
				onClick: close
			}),
			children: "Library"
		}) }), /* @__PURE__ */ jsx(SidebarMenuItem, { children: /* @__PURE__ */ jsx(SidebarMenuButton, {
			isActive: pathname === "/trash",
			render: /* @__PURE__ */ jsx(Link, {
				to: "/trash",
				onClick: close
			}),
			children: "Trash"
		}) })] }) }), /* @__PURE__ */ jsxs(SidebarGroup, { children: [
			/* @__PURE__ */ jsx(SidebarGroupLabel, { children: "Collections" }),
			/* @__PURE__ */ jsx(SidebarMenu, { children: owned.map(({ collectionId, name }) => /* @__PURE__ */ jsx(SidebarMenuItem, { children: /* @__PURE__ */ jsx(SidebarMenuButton, {
				isActive: pathname === `/c/${collectionId}`,
				render: /* @__PURE__ */ jsx(Link, {
					to: "/c/$collectionId",
					params: { collectionId },
					"data-collection-id": collectionId,
					onClick: close
				}),
				children: name
			}) }, collectionId)) }),
			/* @__PURE__ */ jsx("div", {
				className: "px-2",
				children: /* @__PURE__ */ jsx(NameForm, {
					label: "New collection",
					submit: "Create",
					save: async (name) => {
						const created = await create({ name });
						return Result.isFailure(created) ? created.failure._tag : null;
					}
				})
			})
		] })] }),
		/* @__PURE__ */ jsxs(SidebarFooter, { children: [/* @__PURE__ */ jsx(Account, {}), /* @__PURE__ */ jsx(Button, {
			variant: "outline",
			size: "sm",
			onClick: () => void signOut(),
			children: "Sign out"
		})] })
	] });
}
/** Who is signed in. The greeting and the user's ID are there for the checks, out of sight. */
function Account() {
	const me = useQuery(refs.public.users.whoAmI, { greeting: "Hello" });
	return QueryResult.match(me, {
		onLoading: () => /* @__PURE__ */ jsx("p", {
			className: "px-2",
			children: "Loading…"
		}),
		onFailure: (error) => /* @__PURE__ */ jsx("p", {
			role: "alert",
			className: "px-2",
			children: error._tag
		}),
		onSuccess: ({ message, userId, username }) => /* @__PURE__ */ jsxs("p", {
			className: "px-2",
			children: [
				"Signed in as ",
				/* @__PURE__ */ jsx("span", {
					"data-testid": "username",
					children: username
				}),
				/* @__PURE__ */ jsx("span", {
					hidden: true,
					"data-testid": "message",
					children: message
				}),
				/* @__PURE__ */ jsx("span", {
					hidden: true,
					"data-testid": "user-id",
					children: userId
				})
			]
		})
	});
}
function SignedInLayout() {
	const { isLoading, isAuthenticated } = useConvexAuth();
	useRefuseStrayFileDrops();
	if (isLoading) return /* @__PURE__ */ jsx("p", {
		className: "p-6 text-sm",
		children: "Loading…"
	});
	if (!isAuthenticated) return /* @__PURE__ */ jsx(Navigate, { to: "/sign-in" });
	return /* @__PURE__ */ jsxs(SidebarProvider, {
		className: "text-sm",
		children: [/* @__PURE__ */ jsx(AppSidebar, {}), /* @__PURE__ */ jsx(SidebarInset, { children: /* @__PURE__ */ jsx(Outlet, {}) })]
	});
}
export { SignedInLayout as component };
