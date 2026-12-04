import { a as api } from "./router-DlEmHy6C.js";
import { r as signedUrlSeconds } from "./refs-bxeMkS45.js";
import { useEffect, useState } from "react";
import { useConvex } from "convex/react";
// src/library/use-ref-urls.ts
var urlsPerCall = 100;
var retryAfterMs = 5e3;
var usableForMs = (signedUrlSeconds - 600) * 1e3;
function refIdsToSign(refIds, known, now) {
	return refIds.filter((refId) => {
		const signed = known.get(refId);
		return !signed || now - signed.signedAt >= usableForMs;
	});
}
/**
* Signed URLs by ref for one role of each image. A URL is kept until shortly before it
* expires, because a new URL for the same image makes the browser download the image again.
*/
function useRefUrls(refIds, role) {
	const convex = useConvex();
	const [signed, setSigned] = useState(/* @__PURE__ */ new Map());
	const [recheck, setRecheck] = useState(0);
	useEffect(() => {
		const now = Date.now();
		const toSign = refIdsToSign(refIds, signed, now);
		let current = true;
		let timer;
		const recheckIn = (ms) => {
			timer = setTimeout(() => setRecheck((count) => count + 1), ms);
		};
		if (toSign.length > 0) convex.mutation(api.library.urls, {
			refIds: toSign.slice(0, urlsPerCall),
			role
		}).then((fresh) => {
			if (!current) return;
			setSigned((known) => new Map([...known, ...fresh.map(({ refId, url }) => [refId, {
				url,
				signedAt: now
			}])]));
		}, () => {
			if (current) recheckIn(retryAfterMs);
		});
		else if (refIds.length > 0) recheckIn(Math.min(...refIds.map((refId) => signed.get(refId).signedAt)) + usableForMs - now);
		return () => {
			current = false;
			clearTimeout(timer);
		};
	}, [
		convex,
		refIds,
		role,
		signed,
		recheck
	]);
	return signed;
}
export { useRefUrls as n, usableForMs as t };
