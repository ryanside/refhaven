import { n as __exportAll } from "./rolldown-runtime-DYf_mQCB.js";
import { n as validateGallerySearch } from "./view-gxbFlhiH.js";
import "./refs-bxeMkS45.js";
import { HeadContent, Scripts, createFileRoute, createRootRouteWithContext, createRouter, lazyRouteComponent } from "@tanstack/react-router";
import { jsx, jsxs } from "react/jsx-runtime";
import { ConvexAuthProvider } from "@convex-dev/auth/react";
import { ConvexQueryClient } from "@convex-dev/react-query";
import { anyApi, componentsGeneric } from "convex/server";
import { QueryClient } from "@tanstack/react-query";
import { setupRouterSsrQueryIntegration } from "@tanstack/react-router-ssr-query";
// ../../packages/backend/convex/_generated/api.js
/**
* Generated `api` utility.
*
* THIS CODE IS AUTOMATICALLY GENERATED.
*
* To regenerate, run `npx convex dev`.
* @module
*/
/**
* A utility for referencing Convex functions in your app's API.
*
* Usage:
* ```js
* const myFunctionReference = api.myModule.myFunction;
* ```
*/
var api = anyApi;
componentsGeneric();
// ../../packages/ui/src/styles/globals.css?url
var globals_default = "/assets/globals-DIkbZYkL.css";
// src/routes/__root.tsx
var Route$7 = createRootRouteWithContext()({
	head: () => ({
		meta: [
			{ charSet: "utf-8" },
			{
				name: "viewport",
				content: "width=device-width, initial-scale=1"
			},
			{ title: "refhaven" }
		],
		links: [{
			rel: "stylesheet",
			href: globals_default
		}]
	}),
	notFoundComponent: () => /* @__PURE__ */ jsxs("main", {
		className: "p-6",
		children: [/* @__PURE__ */ jsx("h1", { children: "404" }), /* @__PURE__ */ jsx("p", { children: "The requested page could not be found." })]
	}),
	shellComponent: RootDocument
});
function RootDocument({ children }) {
	return /* @__PURE__ */ jsxs("html", {
		lang: "en",
		children: [/* @__PURE__ */ jsx("head", { children: /* @__PURE__ */ jsx(HeadContent, {}) }), /* @__PURE__ */ jsxs("body", { children: [children, /* @__PURE__ */ jsx(Scripts, {})] })]
	});
}
// src/routes/index.tsx
var $$splitComponentImporter$6 = () => import("./routes--jGFGlcZ.js");
var Route$6 = createFileRoute("/")({ component: lazyRouteComponent($$splitComponentImporter$6, "component") });
// src/routes/_app.tsx
var $$splitComponentImporter$5 = () => import("./_app-CmJffn7n.js");
var Route$5 = createFileRoute("/_app")({
	ssr: false,
	component: lazyRouteComponent($$splitComponentImporter$5, "component")
});
/**
* A browser opens a dropped file and leaves the app, unless the page cancels the drag. A page that
* saves dropped files cancels it first, on `document`. This refuses the drag everywhere else.
*/
/** The way to every page: the library, the trash, and each collection. */
/** Who is signed in. The greeting and the user's ID are there for the checks, out of sight. */
// src/routes/sign-in.tsx
var $$splitComponentImporter$4 = () => import("./sign-in-Cf90Cqjq.js");
var Route$4 = createFileRoute("/sign-in")({
	ssr: false,
	component: lazyRouteComponent($$splitComponentImporter$4, "component")
});
// src/routes/_app/library.tsx
var $$splitComponentImporter$3 = () => import("./library-DCKXRDLO.js");
var Route$3 = createFileRoute("/_app/library")({
	validateSearch: validateGallerySearch,
	component: lazyRouteComponent($$splitComponentImporter$3, "component")
});
// src/routes/_app/trash.tsx
var $$splitComponentImporter$2 = () => import("./trash-DEe0sDUc.js");
var Route$2 = createFileRoute("/_app/trash")({ component: lazyRouteComponent($$splitComponentImporter$2, "component") });
// src/routes/_app/c.$collectionId.tsx
var $$splitComponentImporter$1 = () => import("./c._collectionId-l5k2Bu_f.js");
var Route$1 = createFileRoute("/_app/c/$collectionId")({
	validateSearch: validateGallerySearch,
	component: lazyRouteComponent($$splitComponentImporter$1, "component")
});
/** A page with no collection to show. It keeps the title bar, which is the way to the sidebar. */
// src/routes/_app/r.$refId.tsx
var $$splitErrorComponentImporter = () => import("./r._refId-3vvIOPu8.js");
var $$splitComponentImporter = () => import("./r._refId-BmHieKsG.js");
var Route = createFileRoute("/_app/r/$refId")({
	component: lazyRouteComponent($$splitComponentImporter, "component"),
	errorComponent: lazyRouteComponent($$splitErrorComponentImporter, "errorComponent")
});
/** An empty field clears the value, which the server takes as null. */
/** It keeps the title bar, which is the way to the sidebar. */
/** One field of the image, saved on its own submit. `save` resolves to an error tag or null. */
// src/routeTree.gen.ts
var IndexRoute = Route$6.update({
	id: "/",
	path: "/",
	getParentRoute: () => Route$7
});
var AppRoute = Route$5.update({
	id: "/_app",
	getParentRoute: () => Route$7
});
var SignInRoute = Route$4.update({
	id: "/sign-in",
	path: "/sign-in",
	getParentRoute: () => Route$7
});
var AppRouteChildren = {
	AppLibraryRoute: Route$3.update({
		id: "/library",
		path: "/library",
		getParentRoute: () => AppRoute
	}),
	AppTrashRoute: Route$2.update({
		id: "/trash",
		path: "/trash",
		getParentRoute: () => AppRoute
	}),
	AppCCollectionIdRoute: Route$1.update({
		id: "/c/$collectionId",
		path: "/c/$collectionId",
		getParentRoute: () => AppRoute
	}),
	AppRRefIdRoute: Route.update({
		id: "/r/$refId",
		path: "/r/$refId",
		getParentRoute: () => AppRoute
	})
};
var rootRouteChildren = {
	IndexRoute,
	AppRoute: AppRoute._addFileChildren(AppRouteChildren),
	SignInRoute
};
var routeTree = Route$7._addFileChildren(rootRouteChildren)._addFileTypes();
// src/router.tsx
var router_exports = /* @__PURE__ */ __exportAll({ getRouter: () => getRouter });
function getRouter() {
	const convexQueryClient = new ConvexQueryClient("https://colorless-dolphin-900.convex.cloud");
	const queryClient = new QueryClient({ defaultOptions: { queries: {
		queryKeyHashFn: convexQueryClient.hashFn(),
		queryFn: convexQueryClient.queryFn()
	} } });
	convexQueryClient.connect(queryClient);
	const router = createRouter({
		routeTree,
		context: {
			queryClient,
			convexClient: convexQueryClient.convexClient
		},
		scrollRestoration: true,
		defaultPreload: "intent",
		Wrap: ({ children }) => /* @__PURE__ */ jsx(ConvexAuthProvider, {
			client: convexQueryClient.convexClient,
			api: {
				refreshSession: api.session.refreshSession,
				signOut: api.session.signOut,
				isAuthenticated: api.session.isAuthenticated
			},
			children
		})
	});
	setupRouterSsrQueryIntegration({
		router,
		queryClient
	});
	return router;
}
export { api as a, getRouter, Route$3 as i, Route as n, Route$1 as r, router_exports as t };
