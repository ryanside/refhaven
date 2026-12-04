import * as Schema from "effect/Schema";
import * as SchemaTransformation from "effect/SchemaTransformation";
import { FunctionSpec, GenericId, GroupSpec, MiddlewareSpec, Refs, Spec } from "@confect/core";
import * as Struct from "effect/Struct";
import * as Context from "effect/Context";
// ../../packages/backend/confect/refFields.ts
var FileName = Schema.Trim.check(Schema.isNonEmpty(), Schema.isMaxLength(255));
var Note = Schema.Trim.check(Schema.isNonEmpty(), Schema.isMaxLength(1e4));
var isWebUrl = (value) => URL.canParse(value) && ["http:", "https:"].includes(new URL(value).protocol);
var SourceUrl = Schema.Trim.check(Schema.isMaxLength(2048), Schema.makeFilter(isWebUrl, { expected: "an http or https URL" }));
var normalTag = (name) => name.trim().replace(/\s+/g, " ").toLowerCase();
/**
* "Mood", " mood ", and "MOOD" are one tag: trimmed, inner spaces collapsed, and lowercased.
* Decoding puts a name in that form. Encoding takes only a name already in it, so the browser
* never sends a tag that the server would read as another one.
*/
var TagName = Schema.String.pipe(Schema.decode(SchemaTransformation.transform({
	decode: normalTag,
	encode: (name) => name
}))).check(Schema.isNonEmpty(), Schema.isMaxLength(50), Schema.makeFilter((name) => name === normalTag(name), { expected: "a tag that is trimmed, single-spaced, and lowercase" }));
var TagNames = Schema.Array(TagName).check(Schema.isMaxLength(20));
var SearchQuery = Schema.Trim.check(Schema.isNonEmpty(), Schema.isMaxLength(200));
// ../../node_modules/.bun/fractional-indexing@4.0.0/node_modules/fractional-indexing/src/index.js
var BASE_62_DIGITS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
var BASE_52_DIGITS = BASE_62_DIGITS.slice(10);
/**
* Per-alphabet cache mapping each digit's char code to its index, so digit->value
* lookups are a single typed-array load instead of O(alphabet) String.indexOf.
* Keys (and therefore alphabets) are required to be single-byte (char code
* 0-255), so a fixed 256-entry table covers every possible char code.
* @type {Map<string, Uint8Array>}
*/
var digitIndexCache = /* @__PURE__ */ new Map();
/**
* @param {string} digits
* @return {Uint8Array}
*/
function getDigitIndex(digits) {
	let m = digitIndexCache.get(digits);
	if (m === void 0) {
		m = /* @__PURE__ */ new Uint8Array(256);
		for (let i = 0; i < digits.length; i++) m[digits.charCodeAt(i)] = i;
		digitIndexCache.set(digits, m);
	}
	return m;
}
/**
* @param {string} a
* @param {string | null | undefined} b
* @param {string} digits
* @param {Uint8Array} lookup
* @returns {string}
*/
function midpoint(a, b, digits, lookup) {
	const zero = digits[0];
	if (b != null && a >= b) throw new Error(a + " >= " + b);
	if (a.slice(-1) === zero || b && b.slice(-1) === zero) throw new Error("trailing zero");
	if (b) {
		let n = 0;
		while ((a[n] || zero) === b[n]) n++;
		if (n > 0) return b.slice(0, n) + midpoint(a.slice(n), b.slice(n), digits, lookup);
	}
	const digitA = a ? lookup[a.charCodeAt(0)] : 0;
	const digitB = b != null ? lookup[b.charCodeAt(0)] : digits.length;
	if (digitB - digitA > 1) return digits[Math.round(.5 * (digitA + digitB))];
	else if (b && b.length > 1) return b.slice(0, 1);
	else return digits[digitA] + midpoint(a.slice(1), null, digits, lookup);
}
/**
* @param {string} int
* @param {string} intDigits
* @param {Uint8Array} intLookup
* @return {void}
*/
function validateInteger(int, intDigits, intLookup) {
	if (int.length !== getIntegerLength(int[0], intDigits, intLookup)) throw new Error("invalid integer part of order key: " + int);
}
/**
* @param {string} head
* @param {string} intDigits
* @param {Uint8Array} intLookup
* @return {number}
*/
function getIntegerLength(head, intDigits, intLookup) {
	const i = intLookup[head.charCodeAt(0)];
	if (intDigits[i] === head) {
		const half = intDigits.length / 2;
		return i < half ? half - i + 1 : i - half + 2;
	}
	throw new Error("invalid order key head: " + head);
}
/**
* @param {string} key
* @param {string} intDigits
* @param {Uint8Array} intLookup
* @return {string}
*/
function getIntegerPart(key, intDigits, intLookup) {
	const integerPartLength = getIntegerLength(key[0], intDigits, intLookup);
	if (integerPartLength > key.length) throw new Error("invalid order key: " + key);
	return key.slice(0, integerPartLength);
}
/**
* @param {string} key
* @param {string} digits
* @param {string} intDigits
* @param {Uint8Array} intLookup
* @return {void}
*/
function validateOrderKey(key, digits, intDigits, intLookup) {
	if (isSmallestInteger(key, digits, intDigits)) throw new Error("invalid order key: " + key);
	const i = getIntegerPart(key, intDigits, intLookup);
	if (key.slice(i.length).slice(-1) === digits[0]) throw new Error("invalid order key: " + key);
}
/**
* @param {string} x
* @param {string} digits
* @param {Uint8Array} lookup
* @param {string} intDigits
* @param {Uint8Array} intLookup
* @return {string | null}
*/
function incrementInteger(x, digits, lookup, intDigits, intLookup) {
	validateInteger(x, intDigits, intLookup);
	const head = x[0];
	const zero = digits[0];
	let trailing = "";
	for (let i = x.length - 1; i >= 1; i--) {
		const d = lookup[x.charCodeAt(i)] + 1;
		if (d === digits.length) trailing = zero + trailing;
		else return head + x.slice(1, i) + digits[d] + trailing;
	}
	const headIndex = intLookup[head.charCodeAt(0)];
	if (headIndex === intDigits.length - 1) return null;
	const h = intDigits[headIndex + 1];
	const lengthDelta = getIntegerLength(h, intDigits, intLookup) - getIntegerLength(head, intDigits, intLookup);
	return h + (lengthDelta > 0 ? trailing + zero : lengthDelta < 0 ? trailing.slice(1) : trailing);
}
/**
* @param {string} x
* @param {string} digits
* @param {Uint8Array} lookup
* @param {string} intDigits
* @param {Uint8Array} intLookup
* @return {string | null}
*/
function decrementInteger(x, digits, lookup, intDigits, intLookup) {
	validateInteger(x, intDigits, intLookup);
	const head = x[0];
	const last = digits[digits.length - 1];
	let trailing = "";
	for (let i = x.length - 1; i >= 1; i--) {
		const d = lookup[x.charCodeAt(i)] - 1;
		if (d === -1) trailing = last + trailing;
		else return head + x.slice(1, i) + digits[d] + trailing;
	}
	const headIndex = intLookup[head.charCodeAt(0)];
	if (headIndex === 0) return null;
	const h = intDigits[headIndex - 1];
	const lengthDelta = getIntegerLength(h, intDigits, intLookup) - getIntegerLength(head, intDigits, intLookup);
	return h + (lengthDelta > 0 ? trailing + last : lengthDelta < 0 ? trailing.slice(1) : trailing);
}
/**
* Two-level cache keyed by (intDigits, first digit char code). Nesting the maps
* lets us look up with the raw `intDigits` string and a primitive char code,
* avoiding the per-call allocation of a combined string key.
* @type {Map<string, Map<number, string>>}
*/
var repeatedKeysCache = /* @__PURE__ */ new Map();
/**
* @param {string} key
* @param {string} digits
* @param {string} intDigits
*/
function isSmallestInteger(key, digits, intDigits) {
	let byDigit = repeatedKeysCache.get(intDigits);
	if (byDigit === void 0) {
		byDigit = /* @__PURE__ */ new Map();
		repeatedKeysCache.set(intDigits, byDigit);
	}
	const zeroCode = digits.charCodeAt(0);
	let cached = byDigit.get(zeroCode);
	if (cached === void 0) {
		cached = intDigits[0] + digits[0].repeat(intDigits.length / 2);
		byDigit.set(zeroCode, cached);
	}
	return key === cached;
}
/**
* Returns true if every character of `s` has a strictly greater character code
* than the one before it (ascending order, which also rules out duplicates).
* @param {string} s
* @return {boolean}
*/
function isStrictlyAscending(s) {
	for (let i = 1; i < s.length; i++) if (s.charCodeAt(i - 1) >= s.charCodeAt(i)) return false;
	return true;
}
/**
* Returns true if every character of `s` is single-byte (char code < 256). Keys
* are required to be single-byte so digit lookups can use a fixed 256-entry
* table.
* @param {string} s
* @return {boolean}
*/
function isSingleByte(s) {
	for (let i = 0; i < s.length; i++) if (s.charCodeAt(i) > 255) return false;
	return true;
}
/**
* Alphabets that have already passed `validateDigits`. Validation is pure and
* its result never changes, so we cache the alphabet to skip re-scanning it on
* every call. Kept separate from `validatedIntDigits` because the two have
* different rules (an odd-length string is a valid `digits` but not `intDigits`).
* @type {Set<string>}
*/
var validatedDigits = /* @__PURE__ */ new Set();
/**
* Validates a fractional-digit alphabet: at least two characters, in strictly
* ascending character-code order.
* @param {string} digits
* @return {void}
*/
function validateDigits(digits) {
	if (validatedDigits.has(digits)) return;
	if (digits.length < 2 || !isStrictlyAscending(digits)) throw new Error("digits must be at least 2 characters in strictly ascending character code order: " + digits);
	if (!isSingleByte(digits)) throw new Error("digits must be single-byte (char code 0-255): " + digits);
	validatedDigits.add(digits);
}
/**
* Alphabets that have already passed `validateIntDigits`.
* @type {Set<string>}
*/
var validatedIntDigits = /* @__PURE__ */ new Set();
/**
* Validates a head-marker alphabet: an even number of at least two characters
* (its two halves are the negative- and positive-length heads), in strictly
* ascending character-code order.
* @param {string} intDigits
* @return {void}
*/
function validateIntDigits(intDigits) {
	if (validatedIntDigits.has(intDigits)) return;
	if (intDigits.length < 2 || intDigits.length % 2 !== 0 || !isStrictlyAscending(intDigits)) throw new Error("intDigits must be an even number of at least 2 characters in strictly ascending character code order: " + intDigits);
	if (!isSingleByte(intDigits)) throw new Error("intDigits must be single-byte (char code 0-255): " + intDigits);
	validatedIntDigits.add(intDigits);
}
/**
* Generates an order key that sorts between `a` and `b`.
*
* `a` is the lower bound: an order key, or null for the start.
* `b` is the upper bound: an order key, or null for the end.
* When both are non-null, they may be passed in either order.
*
* `digits` is the alphabet, e.g. '0123456789' for base 10. Its characters
* must be single-byte (char code 0-255) and in ascending character code order;
* both are validated. It may otherwise be any alphabet (it does not need to
* contain 0-9, A-Z or a-z). Because `intDigits` defaults to `digits`, an
* odd-length `digits` must be paired with an explicit even-length `intDigits`.
*
* Note that `digits` only defines the *digit values* of a key. The integer
* part of every key also begins with a length/magnitude marker (a "head") drawn
* from the `intDigits` alphabet. The head only ever occupies the first position
* and is only compared against other heads, which is why `digits` and
* `intDigits` may overlap (or be identical) and keys still sort correctly.
*
* `intDigits` is the head alphabet: a single alphabet in ascending
* (lexicographical) character order, with even length. Its first half are the
* negative-length heads and its second half the positive-length heads. The
* outermost characters mark the longest integer parts and the two characters
* straddling the midpoint mark the shortest (length 2). The integer part may
* grow until it reaches the outermost heads, so a shorter alphabet limits how
* large/small a key's integer part can become.
*
* `intDigits` defaults to `digits`, so a base-10 alphabet produces self-headed
* keys like "50", "600" or "49". When `digits` is also omitted it falls back to
* BASE_52_DIGITS (A-Z/a-z), giving the classic "a0", "b00", "Z9" form. Note that
* passing `digits` explicitly (even BASE_62_DIGITS) makes the keys self-headed;
* only omitting `digits` entirely yields the A-Z/a-z heads.
*
* @example
* // base 10: heads come from `digits` itself. The first half (0-4) are negative
* // heads, the second half (5-9) positive heads, and 4/5 mark the shortest
* // (length-2) integer parts.
* generateKeyBetween(null, null, "0123456789"); // => "50"
*
* @param {string | null | undefined} a
* @param {string | null | undefined} b
* @param {string=} digits
* @param {string=} intDigits
* @return {string}
*/
function generateKeyBetween(a, b, digits = void 0, intDigits = void 0) {
	if (intDigits !== void 0) validateIntDigits(intDigits);
	else intDigits = digits ?? BASE_52_DIGITS;
	if (digits !== void 0) validateDigits(digits);
	else digits = BASE_62_DIGITS;
	const lookup = getDigitIndex(digits);
	const intLookup = getDigitIndex(intDigits);
	if (a != null) validateOrderKey(a, digits, intDigits, intLookup);
	if (b != null) validateOrderKey(b, digits, intDigits, intLookup);
	if (a != null && b != null) {
		if (a > b) {
			const temp = a;
			a = b;
			b = temp;
		}
	}
	if (a == null) {
		if (b == null) return intDigits[intDigits.length / 2] + digits[0];
		const ib = getIntegerPart(b, intDigits, intLookup);
		const fb = b.slice(ib.length);
		if (isSmallestInteger(ib, digits, intDigits)) return ib + midpoint("", fb, digits, lookup);
		if (ib < b) return ib;
		const res = decrementInteger(ib, digits, lookup, intDigits, intLookup);
		if (res == null) throw new Error("cannot decrement any more");
		return res;
	}
	if (b == null) {
		const ia = getIntegerPart(a, intDigits, intLookup);
		const fa = a.slice(ia.length);
		const i = incrementInteger(ia, digits, lookup, intDigits, intLookup);
		return i == null ? ia + midpoint(fa, null, digits, lookup) : i;
	}
	const ia = getIntegerPart(a, intDigits, intLookup);
	const fa = a.slice(ia.length);
	const ib = getIntegerPart(b, intDigits, intLookup);
	const fb = b.slice(ib.length);
	if (ia === ib) return ia + midpoint(fa, fb, digits, lookup);
	const i = incrementInteger(ia, digits, lookup, intDigits, intLookup);
	if (i == null) throw new Error("cannot increment any more");
	if (i < b) return i;
	return ia + midpoint(fa, null, digits, lookup);
}
/**
* same preconditions as generateKeysBetween.
* n >= 0.
* Returns an array of n distinct keys in sorted order.
* If a and b are both null, returns [a0, a1, ...]
* If one or the other is null, returns consecutive "integer"
* keys.  Otherwise, returns relatively short keys between
* a and b.
* @param {string | null | undefined} a
* @param {string | null | undefined} b
* @param {number} n
* @param {string=} digits
* @param {string=} intDigits
* @return {string[]}
*/
function generateNKeysBetween(a, b, n, digits = void 0, intDigits = void 0) {
	if (intDigits !== void 0) validateIntDigits(intDigits);
	else intDigits = digits ?? BASE_52_DIGITS;
	if (digits !== void 0) validateDigits(digits);
	else digits = BASE_62_DIGITS;
	if (n === 0) return [];
	if (n === 1) return [generateKeyBetween(a, b, digits, intDigits)];
	if (b == null) {
		let c = generateKeyBetween(a, b, digits, intDigits);
		const result = [c];
		for (let i = 0; i < n - 1; i++) {
			c = generateKeyBetween(c, b, digits, intDigits);
			result.push(c);
		}
		return result;
	}
	if (a == null) {
		let c = generateKeyBetween(a, b, digits, intDigits);
		const result = [c];
		for (let i = 0; i < n - 1; i++) {
			c = generateKeyBetween(a, c, digits, intDigits);
			result.push(c);
		}
		result.reverse();
		return result;
	}
	const mid = Math.floor(n / 2);
	const c = generateKeyBetween(a, b, digits, intDigits);
	return [
		...generateNKeysBetween(a, c, mid, digits, intDigits),
		c,
		...generateNKeysBetween(c, b, n - mid - 1, digits, intDigits)
	];
}
// ../../packages/scene/src/layout.ts
function boundsOf(frames) {
	let [left, top, right, bottom] = [
		Infinity,
		Infinity,
		-Infinity,
		-Infinity
	];
	for (const { x, y, width, height, scale, rotation } of frames) {
		const cos = Math.abs(Math.cos(rotation));
		const sin = Math.abs(Math.sin(rotation));
		const halfWidth = (width * cos + height * sin) * scale / 2;
		const halfHeight = (width * sin + height * cos) * scale / 2;
		left = Math.min(left, x - halfWidth);
		top = Math.min(top, y - halfHeight);
		right = Math.max(right, x + halfWidth);
		bottom = Math.max(bottom, y + halfHeight);
	}
	return left === Infinity ? null : {
		left,
		top,
		right,
		bottom
	};
}
/** Returns `count` z keys, in order, that sort above every key in `existing`. */
function zAbove(existing, count) {
	let top = null;
	for (const z of existing) if (top === null || z > top) top = z;
	return generateNKeysBetween(top, null, count);
}
/** Returns `count` z keys, in order, that sort below every key in `existing`. */
function zBelow(existing, count) {
	let bottom = null;
	for (const z of existing) if (bottom === null || z < bottom) bottom = z;
	return generateNKeysBetween(null, bottom, count);
}
var zAlphabet = /^[0-9A-Za-z]+$/;
/** Whether `z` is a key that `zAbove` can sort above. A character outside base 62 would sort above every key it makes. */
function isZ(z) {
	if (!zAlphabet.test(z)) return false;
	try {
		generateKeyBetween(z, null);
		return true;
	} catch {
		return false;
	}
}
// ../../packages/scene/src/camera.ts
var minZoom = .01;
/** Moves the view by a screen distance, so the content moves the other way. */
function panBy(camera, screenDelta) {
	return {
		x: camera.x + screenDelta.x / camera.zoom,
		y: camera.y + screenDelta.y / camera.zoom,
		zoom: camera.zoom
	};
}
/** Sets the zoom, clamped to its range, and keeps the world point under `screen` where it is. */
function zoomAt(camera, screen, zoom) {
	const next = Math.min(64, Math.max(minZoom, zoom));
	const world = screenToWorld(camera, screen);
	return {
		x: world.x - screen.x / next,
		y: world.y - screen.y / next,
		zoom: next
	};
}
var boxOf = (item) => boundsOf([{
	...item,
	scale: 1
}]);
/** A camera that shows every item, centered, with a margin, at no more than 100%. */
function fitCamera(viewport, items, margin = 40) {
	const bounds = boundsOf([...items].map((item) => ({
		...item,
		scale: 1
	})));
	if (!bounds) return {
		x: 0,
		y: 0,
		zoom: 1
	};
	const zoom = Math.min(64, Math.max(minZoom, Math.min(1, (viewport.width - 2 * margin) / (bounds.right - bounds.left), (viewport.height - 2 * margin) / (bounds.bottom - bounds.top))));
	return {
		x: (bounds.left + bounds.right) / 2 - viewport.width / 2 / zoom,
		y: (bounds.top + bounds.bottom) / 2 - viewport.height / 2 / zoom,
		zoom
	};
}
/** The items that overlap the viewport grown by `margin` screen pixels on each side. */
function itemsInView(items, camera, viewport, margin) {
	const left = camera.x - margin / camera.zoom;
	const top = camera.y - margin / camera.zoom;
	const right = camera.x + (viewport.width + margin) / camera.zoom;
	const bottom = camera.y + (viewport.height + margin) / camera.zoom;
	return [...items].filter((item) => {
		const box = boxOf(item);
		return box.left < right && box.right > left && box.top < bottom && box.bottom > top;
	});
}
/** The image an item needs: the thumbnail until its longer edge passes `thumbnailEdge` device pixels. */
function imageRole(item, devicePixelsPerUnit) {
	return Math.max(item.width, item.height) * devicePixelsPerUnit > 512 ? "display" : "thumbnail";
}
// ../../packages/scene/src/group.ts
/**
* The selection rule of groups: the keys of the items that `keys` names, and of every other item in
* a group that one of them is in. A key that names no item of `items` is left out.
*/
function grouped(items, keys) {
	const named = new Set(keys);
	const groups = new Set(items.flatMap((item) => named.has(item.key) && item.group ? [item.group] : []));
	return new Set(items.flatMap((item) => named.has(item.key) || item.group && groups.has(item.group) ? [item.key] : []));
}
// ../../packages/scene/src/history.ts
/** The most ops `canvas.apply` takes in one call. */
var maxOpsPerCall = 1e3;
/** The ops of one edit as the calls that carry them, each within the budget of a call. */
var callsOf = (ops) => Array.from({ length: Math.ceil(ops.length / maxOpsPerCall) }, (_, call) => ops.slice(call * maxOpsPerCall, (call + 1) * maxOpsPerCall));
var patchTo = ({ key, ...fields }) => ({
	op: "patch",
	key,
	fields
});
/** Patching items: the old fields to undo, and the new ones to redo. */
var patchEntry = (from, to) => ({
	undo: from.map(patchTo),
	redo: to.map(patchTo)
});
/** The op that puts an item back as it is, at its place in the stack. */
var restoreOp = (item) => item.kind === "image" ? {
	op: "add",
	refId: item.refId,
	x: item.x,
	y: item.y,
	z: item.z
} : {
	op: "addNote",
	key: item.key,
	x: item.x,
	y: item.y,
	scale: item.scale,
	rotation: item.rotation,
	z: item.z,
	text: item.text,
	color: item.color,
	...item.base
};
/**
* Removing items. An add with the old z puts each back at its old place in the stack. That is one
* op per item each way, so a removal that one call could make can be undone by one call.
*/
var removalEntry = (items) => ({
	undo: items.map(restoreOp),
	redo: items.map(({ key }) => ({
		op: "remove",
		key
	}))
});
/** Adding a note: the removal of it, the other way round. */
var noteEntry = (note) => ({
	undo: [{
		op: "remove",
		key: note.key
	}],
	redo: [note]
});
/**
* Adding Refs at points. An image item's key is its Ref's ID. An add whose place in the stack is
* known keeps it, so a redo puts the item back there.
*/
var addEntry = (adds) => ({
	undo: adds.map(({ refId }) => ({
		op: "remove",
		key: refId
	})),
	redo: adds.map(({ refId, x, y, z }) => z === void 0 ? {
		op: "add",
		refId,
		x,
		y
	} : {
		op: "add",
		refId,
		x,
		y,
		z
	})
});
/**
* Putting items in a new group under `key`, which takes each out of the group it was in. Undone by
* removing the group and giving each item the `parent` it had, which may name a removed group. Null
* for fewer than two items, or for items that are already one group.
*/
var groupEntry = (chosen, key) => {
	const groups = new Set(chosen.map((item) => item.group ?? null));
	if (chosen.length < 2 || groups.size === 1 && !groups.has(null)) return null;
	return {
		undo: [{
			op: "remove",
			key
		}, ...chosen.map((item) => ({
			op: "patch",
			key: item.key,
			fields: { parent: item.parent ?? null }
		}))],
		redo: [{
			op: "addGroup",
			key
		}, ...chosen.map((item) => ({
			op: "patch",
			key: item.key,
			fields: { parent: key }
		}))]
	};
};
/**
* Removing every group that one of the chosen items is in. Each member keeps its `parent`, which
* counts for nothing while its group is removed. So bringing each group back under its key undoes
* it, also for a member that is out of view, such as one whose image is in the trash. Null when no
* chosen item is in a group.
*/
var ungroupEntry = (chosen) => {
	const groups = [...new Set(chosen.flatMap((item) => item.group ? [item.group] : []))];
	if (groups.length === 0) return null;
	return {
		undo: groups.map((key) => ({
			op: "addGroup",
			key
		})),
		redo: groups.map((key) => ({
			op: "remove",
			key
		}))
	};
};
/** The fields that the ops' patches set, for each patch that sets one. */
var patchedFields = (ops) => ops.flatMap((op) => op.op === "patch" && Object.keys(op.fields).length > 0 ? [{
	key: op.key,
	...op.fields
}] : []);
/**
* The undo and redo stacks of one canvas for the page's session. Undo and redo move an entry to the
* other stack at once and return it, for the caller to apply. An entry whose call fails is dropped.
*/
function createHistory() {
	let done = [];
	let undone = [];
	let summary = {
		canUndo: false,
		canRedo: false
	};
	const listeners = /* @__PURE__ */ new Set();
	const changed = () => {
		const canUndo = done.length > 0;
		const canRedo = undone.length > 0;
		if (canUndo !== summary.canUndo || canRedo !== summary.canRedo) summary = {
			canUndo,
			canRedo
		};
		for (const listener of listeners) listener();
	};
	return {
		subscribe(listener) {
			listeners.add(listener);
			return () => listeners.delete(listener);
		},
		summary: () => summary,
		/** A new edit. It empties the redo stack. */
		record(entry) {
			done = [...done, entry];
			undone = [];
			changed();
		},
		undo() {
			const entry = done.at(-1);
			if (!entry) return null;
			done = done.slice(0, -1);
			undone = [...undone, entry];
			changed();
			return entry;
		},
		redo() {
			const entry = undone.at(-1);
			if (!entry) return null;
			undone = undone.slice(0, -1);
			done = [...done, entry];
			changed();
			return entry;
		},
		/** Takes an entry out of whichever stack holds it, and keeps the rest. */
		drop(entry) {
			done = done.filter((candidate) => candidate !== entry);
			undone = undone.filter((candidate) => candidate !== entry);
			changed();
		}
	};
}
// ../../packages/scene/src/hit.ts
/** Whether the item's rotated rectangle holds the world point. */
function contains(item, point) {
	const dx = point.x - item.x;
	const dy = point.y - item.y;
	const cos = Math.cos(item.rotation);
	const sin = Math.sin(item.rotation);
	return Math.abs(dx * cos + dy * sin) <= item.width / 2 && Math.abs(-dx * sin + dy * cos) <= item.height / 2;
}
/** Orders items from the bottom of the stack to the top. Items with the same z are ordered by key. */
var stackOrder = (a, b) => a.z < b.z ? -1 : a.z > b.z ? 1 : a.key < b.key ? -1 : a.key > b.key ? 1 : 0;
/** The topmost item whose rectangle holds the world point. */
function topmostAt(items, point) {
	let top;
	for (const item of items) if (contains(item, point) && (!top || stackOrder(item, top) > 0)) top = item;
	return top;
}
/**
* The items whose own rotated rectangle overlaps the upright rectangle between two world corners,
* in either order. An item that only the upright box around it would overlap is left out.
*/
function touching(items, corner, opposite) {
	const x = (corner.x + opposite.x) / 2;
	const y = (corner.y + opposite.y) / 2;
	const halfWidth = Math.abs(corner.x - opposite.x) / 2;
	const halfHeight = Math.abs(corner.y - opposite.y) / 2;
	return [...items].filter((item) => {
		const dx = item.x - x;
		const dy = item.y - y;
		const cos = Math.cos(item.rotation);
		const sin = Math.sin(item.rotation);
		const [absCos, absSin] = [Math.abs(cos), Math.abs(sin)];
		return Math.abs(dx) <= halfWidth + (item.width * absCos + item.height * absSin) / 2 && Math.abs(dy) <= halfHeight + (item.width * absSin + item.height * absCos) / 2 && Math.abs(dx * cos + dy * sin) <= item.width / 2 + halfWidth * absCos + halfHeight * absSin && Math.abs(-dx * sin + dy * cos) <= item.height / 2 + halfWidth * absSin + halfHeight * absCos;
	});
}
// ../../packages/scene/src/note.ts
/** The colors a note's text can have. The browser maps each name to a color that reads on the canvas. */
var noteColors = [
	"black",
	"red",
	"orange",
	"green",
	"blue",
	"purple"
];
/** The most characters a note's text holds. The server refuses more, and the editor stops there. */
var maxNoteText = 2e3;
/** A note's type at scale 1, in world units. A line wraps at `maxWidth`, padding included. */
var noteType = {
	size: 16,
	lineHeight: 22,
	padding: 6,
	maxWidth: 320
};
/**
* The lines a note's text is drawn in: each line of the text, wrapped at spaces to fit `width`,
* and a word too long for a line broken between characters.
*/
function wrapNote(text, measure, width) {
	const lines = [];
	for (const paragraph of text.split("\n")) {
		let line = "";
		for (const word of paragraph.split(/(?<= )/)) {
			if (measure(line + word.trimEnd()) <= width) {
				line += word;
				continue;
			}
			if (line !== "") lines.push(line.trimEnd());
			line = "";
			for (const character of word) {
				if (line !== "" && measure(line + character) > width) {
					lines.push(line);
					line = "";
				}
				line += character;
			}
		}
		lines.push(line.trimEnd());
	}
	return lines;
}
/** The box a note's text needs at scale 1: its widest line and its lines, with the padding around them. */
function noteBox(text, measure) {
	const { lineHeight, padding, maxWidth } = noteType;
	const lines = wrapNote(text, measure, maxWidth - 2 * padding);
	return {
		width: Math.max(1, ...lines.map(measure)) + 2 * padding,
		height: lines.length * lineHeight + 2 * padding
	};
}
var noteTextureEdge = 2048;
/** The texture size for a note's box: `noteDensity` pixels per unit, less when that would pass `noteTextureEdge`. */
function noteTextureSize(box) {
	const density = Math.min(4, noteTextureEdge / Math.max(box.width, box.height));
	return {
		width: Math.max(1, Math.round(box.width * density)),
		height: Math.max(1, Math.round(box.height * density)),
		density
	};
}
/** The world point of a note's top-left corner, turned with it. `width` and `height` are its box at scale 1. */
function topLeftOf({ x, y, width, height, scale, rotation }) {
	const dx = -width / 2 * scale;
	const dy = -height / 2 * scale;
	return {
		x: x + dx * Math.cos(rotation) - dy * Math.sin(rotation),
		y: y + dx * Math.sin(rotation) + dy * Math.cos(rotation)
	};
}
/** The center of a box of `size` whose top-left corner is at `corner`, at the note's scale and rotation. */
function centerFrom(corner, size, { scale, rotation }) {
	const dx = size.width / 2 * scale;
	const dy = size.height / 2 * scale;
	return {
		x: corner.x + dx * Math.cos(rotation) - dy * Math.sin(rotation),
		y: corner.y + dx * Math.sin(rotation) + dy * Math.cos(rotation)
	};
}
// ../../packages/scene/src/transform.ts
/** Where each resize handle sits on its frame, in half its width and half its height from the center. */
var handles = {
	nw: {
		x: -1,
		y: -1
	},
	n: {
		x: 0,
		y: -1
	},
	ne: {
		x: 1,
		y: -1
	},
	e: {
		x: 1,
		y: 0
	},
	se: {
		x: 1,
		y: 1
	},
	s: {
		x: 0,
		y: 1
	},
	sw: {
		x: -1,
		y: 1
	},
	w: {
		x: -1,
		y: 0
	}
};
/** Rotate snaps to steps of this many radians, 15 degrees, while Shift is held. */
var snapStep = Math.PI / 12;
var turn = (point, angle) => ({
	x: point.x * Math.cos(angle) - point.y * Math.sin(angle),
	y: point.x * Math.sin(angle) + point.y * Math.cos(angle)
});
/** One item's own rectangle, or the upright box around several. */
function frameOf(items) {
	if (items.length === 1) {
		const { x, y, width, height, rotation } = items[0];
		return {
			x,
			y,
			width,
			height,
			rotation
		};
	}
	const box = boundsOf(items.map((item) => ({
		...item,
		scale: 1
	})));
	if (!box) return null;
	return {
		x: (box.left + box.right) / 2,
		y: (box.top + box.bottom) / 2,
		width: box.right - box.left,
		height: box.bottom - box.top,
		rotation: 0
	};
}
var pointAt = (frame, { x, y }) => {
	const offset = turn({
		x: x * frame.width / 2,
		y: y * frame.height / 2
	}, frame.rotation);
	return {
		x: frame.x + offset.x,
		y: frame.y + offset.y
	};
};
/**
* Scales the items by one factor about the frame's point opposite the handle, as the pointer
* moves from `from` to `to`. The factor is how far the handle has moved along the line from that
* point, so a corner and an edge both keep the aspect ratio. The frame's longer edge stays at
* least `minEdge` long.
*/
function resized(items, frame, handle, from, to, minEdge) {
	const grip = handles[handle];
	const about = pointAt(frame, {
		x: -grip.x,
		y: -grip.y
	});
	const start = pointAt(frame, grip);
	const reach = {
		x: start.x - about.x,
		y: start.y - about.y
	};
	const factor = Math.max(1 + ((to.x - from.x) * reach.x + (to.y - from.y) * reach.y) / (reach.x ** 2 + reach.y ** 2), Math.min(1, minEdge / Math.max(frame.width, frame.height)));
	return new Map([...items].map(([key, pose]) => [key, {
		x: about.x + (pose.x - about.x) * factor,
		y: about.y + (pose.y - about.y) * factor,
		scale: pose.scale * factor,
		rotation: pose.rotation
	}]));
}
/**
* Turns the items about `center` by the angle the pointer sweeps around it from `from` to `to`.
* With `snap`, one item ends at a whole number of `snapStep`s, and several items turn by one.
*/
function rotated(items, center, from, to, snap) {
	const swept = Math.atan2(to.y - center.y, to.x - center.x) - Math.atan2(from.y - center.y, from.x - center.x);
	const angle = Math.atan2(Math.sin(swept), Math.cos(swept));
	const toStep = (value) => Math.round(value / snapStep) * snapStep;
	const [only] = items.size === 1 ? items.values() : [];
	const by = !snap ? angle : only ? toStep(only.rotation + angle) - only.rotation : toStep(angle);
	return new Map([...items].map(([key, pose]) => {
		const offset = turn({
			x: pose.x - center.x,
			y: pose.y - center.y
		}, by);
		return [key, {
			x: center.x + offset.x,
			y: center.y + offset.y,
			scale: pose.scale,
			rotation: pose.rotation + by
		}];
	}));
}
// ../../packages/scene/src/store.ts
/** The fields that each editing gesture saves. */
var savedFields = {
	dragging: ({ x, y }) => ({
		x,
		y
	}),
	resizing: ({ x, y, scale }) => ({
		x,
		y,
		scale
	}),
	rotating: ({ x, y, rotation }) => ({
		x,
		y,
		rotation
	})
};
/**
* The fields of `to` that differ from `from`, with both values. A patch names only these, so a
* turn of one item about its own center does not write its place over another tab's move (C11).
* A place is one value: when either of `x` and `y` changed, both are named.
*/
var changedFields = (from, to) => {
	const moved = to.x !== from.x || to.y !== from.y;
	const fields = Object.keys(to).filter((field) => field === "x" || field === "y" ? moved : to[field] !== from[field]);
	const only = (pose) => Object.fromEntries(fields.map((field) => [field, pose[field]]));
	return fields.length === 0 ? null : {
		from: only(from),
		to: only(to)
	};
};
var poseOf = ({ x, y, scale, rotation }) => ({
	x,
	y,
	scale,
	rotation
});
var sized = ({ deletedAt, ...item }) => ({
	...item,
	base: {
		width: item.width,
		height: item.height
	},
	width: item.width * item.scale,
	height: item.height * item.scale
});
/**
* The canvas's state outside React: items, camera, selection, and gesture. An edited item keeps its
* local pose from the start of the gesture, or from `hold`, until the server state includes the
* save. A note or a group this client adds is there at once, because its key is made here. The
* selection holds whole groups, by `grouped`, except while a gesture edits it.
*/
function createSceneStore() {
	let rev = -1;
	let fitted = false;
	let viewport = {
		width: 0,
		height: 0
	};
	let camera = {
		x: 0,
		y: 0,
		zoom: 1
	};
	let gesture = { kind: "idle" };
	let selection = /* @__PURE__ */ new Set();
	let editing = null;
	let saves = 0;
	const server = /* @__PURE__ */ new Map();
	const groups = /* @__PURE__ */ new Set();
	const pending = /* @__PURE__ */ new Map();
	const heldFields = (key) => Object.fromEntries([...pending.get(key) ?? []].map(([field, { value }]) => [field, value]));
	const added = /* @__PURE__ */ new Map();
	const addedGroups = /* @__PURE__ */ new Map();
	const exists = (key) => server.has(key) || added.has(key);
	const isGroup = (key) => groups.has(key) || addedGroups.has(key);
	const all = () => [...server.values(), ...[...added.values()].flatMap(({ item }) => server.has(item.key) ? [] : [item])];
	const listeners = /* @__PURE__ */ new Set();
	let shown = null;
	let summary = {
		items: 0,
		selected: 0,
		camera
	};
	const changed = () => {
		shown = null;
		const next = {
			items: all().length,
			selected: selection.size,
			camera
		};
		if (next.items !== summary.items || next.selected !== summary.selected || next.camera !== summary.camera) summary = next;
		for (const listener of listeners) listener();
	};
	/** The poses the gesture gives its items now, or null when it changes none. */
	const live = () => {
		if (gesture.kind === "idle" || gesture.kind === "panning" || gesture.kind === "marquee" || !gesture.moved) return null;
		const to = screenToWorld(camera, gesture.pointer);
		switch (gesture.kind) {
			case "dragging": {
				const dx = to.x - gesture.fromWorld.x;
				const dy = to.y - gesture.fromWorld.y;
				return new Map([...gesture.origins].map(([key, pose]) => [key, {
					...pose,
					x: pose.x + dx,
					y: pose.y + dy
				}]));
			}
			case "resizing": return resized(gesture.origins, gesture.frame, gesture.handle, gesture.fromWorld, to, 8 / camera.zoom);
			case "rotating": return rotated(gesture.origins, gesture.center, gesture.fromWorld, to, gesture.snap);
		}
	};
	const items = () => {
		if (shown) return shown;
		const now = live();
		shown = all().map((item) => {
			const held = {
				...item,
				...heldFields(item.key),
				...now?.get(item.key)
			};
			return held.parent && isGroup(held.parent) ? {
				...sized(held),
				group: held.parent
			} : sized(held);
		});
		return shown;
	};
	const selected = () => items().filter((item) => selection.has(item.key));
	/** Selects the items `keys` names, and every other item of a group that one of them is in. */
	const select = (keys) => {
		shown = null;
		selection = grouped(items(), keys);
	};
	const settle = () => {
		for (const [key, held] of pending) {
			for (const [field, local] of held) if (local.rev !== null && local.rev <= rev) held.delete(field);
			if (held.size === 0 || !exists(key)) pending.delete(key);
		}
		for (const adds of [added, addedGroups]) for (const [key, { rev: savedRev }] of adds) if (savedRev !== null && savedRev <= rev) adds.delete(key);
	};
	/**
	* Keeps the selection to whole groups of the items on the canvas, after a change to the items or
	* to what is held. A gesture that edits the selection moves the items it began with, so while one
	* runs the selection only lets go of items that left. `release` takes in the rest of each group.
	*/
	const reselect = () => {
		if (gesture.kind === "dragging" || gesture.kind === "resizing" || gesture.kind === "rotating") selection = new Set([...selection].filter(exists));
		else select(selection);
	};
	/**
	* Lets go of every item the server state no longer holds: in the pending edits, in the gesture,
	* and in the selection. A gesture whose last item left has nothing to edit, so it ends.
	*/
	const forgetMissing = () => {
		settle();
		if (gesture.kind === "dragging" || gesture.kind === "resizing" || gesture.kind === "rotating") {
			const origins = new Map([...gesture.origins].filter(([key]) => exists(key)));
			if (origins.size === 0) gesture = { kind: "idle" };
			else if (gesture.kind === "dragging") {
				const { collapseTo } = gesture;
				gesture = {
					...gesture,
					origins,
					collapseTo: collapseTo !== null && exists(collapseTo) ? collapseTo : null
				};
			} else gesture = {
				...gesture,
				origins
			};
		}
		reselect();
	};
	/**
	* Shows the notes and groups the ops add and the fields their patches set at once, and keeps
	* them until their save is settled. A field held by an earlier save that is not settled yet
	* stays, so a resize right after a turn keeps both.
	*/
	const hold = (ops) => {
		const save = ++saves;
		for (const op of ops) if (op.op === "addGroup") addedGroups.set(op.key, {
			save,
			rev: null
		});
		else if (op.op === "addNote") {
			const { op: _, ...note } = op;
			added.set(note.key, {
				item: {
					kind: "note",
					...note
				},
				save,
				rev: null
			});
		}
		for (const { key, ...fields } of patchedFields(ops)) {
			if (!exists(key)) continue;
			const held = pending.get(key) ?? /* @__PURE__ */ new Map();
			for (const [field, value] of Object.entries(fields)) held.set(field, {
				value,
				save,
				rev: null
			});
			pending.set(key, held);
		}
		reselect();
		changed();
		return save;
	};
	const setCamera = (next) => {
		camera = next;
		changed();
	};
	return {
		subscribe(listener) {
			listeners.add(listener);
			return () => listeners.delete(listener);
		},
		summary: () => summary,
		items,
		camera: () => camera,
		viewport: () => viewport,
		selection: () => selection,
		/** The key of the note open in the editor, which the editor shows in its place. */
		editing: () => editing,
		gesture: () => gesture,
		/** The selection's frame: one item's own rectangle, or the upright box around several. */
		frame: () => frameOf(selected()),
		selected,
		/** The server revision the store has applied. */
		rev: () => rev,
		/**
		* Replaces every item with a snapshot, and returns whether it did. A snapshot older than the
		* state the store already holds is left out, because it would undo changes applied since.
		* The first snapshot also fits the camera to the items.
		*/
		loadSnapshot(snapshot) {
			if (snapshot.rev < rev) return false;
			rev = snapshot.rev;
			server.clear();
			groups.clear();
			for (const item of snapshot.items) if (item.kind === "group") groups.add(item.key);
			else server.set(item.key, item);
			forgetMissing();
			if (!fitted) {
				fitted = true;
				camera = fitCamera(viewport, [...server.values()].map(sized));
			}
			changed();
			return true;
		},
		/** Applies the items written since the snapshot. An item in a gesture keeps its gesture pose. */
		applyChanges(changes) {
			if (changes.rev < rev) return;
			rev = changes.rev;
			for (const item of changes.items) if (item.kind === "group") {
				if (item.deletedAt === void 0) groups.add(item.key);
				else groups.delete(item.key);
			} else if (item.deletedAt === void 0) server.set(item.key, item);
			else server.delete(item.key);
			forgetMissing();
			changed();
		},
		hold,
		/**
		* Whether every item and group the ops patch or remove is on the canvas or added by the same
		* ops. A `parent` is not looked at, because it may name a removed group.
		*/
		applies(ops) {
			const adding = new Set(ops.flatMap((op) => op.op === "add" ? [op.refId] : op.op === "patch" || op.op === "remove" ? [] : [op.key]));
			return ops.every((op) => op.op !== "patch" && op.op !== "remove" || exists(op.key) || isGroup(op.key) || adding.has(op.key));
		},
		/** The save of a hold wrote `savedRev`. Its items show the server state from that rev on. */
		acknowledge(save, savedRev) {
			for (const held of pending.values()) for (const local of held.values()) if (local.save === save) local.rev = savedRev;
			for (const add of [...added.values(), ...addedGroups.values()]) if (add.save === save) add.rev = savedRev;
			settle();
			reselect();
			changed();
		},
		/** The save of a hold failed, so its items go back to the server state. */
		reject(save) {
			for (const held of pending.values()) for (const [field, local] of held) if (local.save === save) held.delete(field);
			for (const adds of [added, addedGroups]) for (const [key, add] of adds) if (add.save === save) adds.delete(key);
			forgetMissing();
			changed();
		},
		setViewport(size) {
			viewport = size;
			changed();
		},
		scroll(screenDelta) {
			setCamera(panBy(camera, screenDelta));
		},
		zoom(screen, factor) {
			setCamera(zoomAt(camera, screen, camera.zoom * factor));
		},
		selectAll() {
			select(all().map(({ key }) => key));
			changed();
		},
		setEditing(key) {
			editing = key;
			changed();
		},
		clearSelection() {
			selection = /* @__PURE__ */ new Set();
			changed();
		},
		startPan(screen) {
			gesture = {
				kind: "panning",
				last: screen
			};
			changed();
		},
		/**
		* A primary press: selects per the click rules, and starts a drag when it lands on a selected
		* item. On empty canvas it starts a marquee.
		*/
		press(screen, shift) {
			const hit = topmostAt(items(), screenToWorld(camera, screen));
			if (!hit) {
				gesture = {
					kind: "marquee",
					from: screen,
					fromWorld: screenToWorld(camera, screen),
					pointer: screen,
					moved: false,
					add: shift
				};
				changed();
				return;
			}
			const wasSelected = selection.has(hit.key);
			if (shift && wasSelected) {
				const group = grouped(items(), [hit.key]);
				selection = new Set([...selection].filter((key) => !group.has(key)));
			} else if (shift) select([...selection, hit.key]);
			else if (!wasSelected) select([hit.key]);
			if (selection.has(hit.key)) {
				const origins = new Map(selected().map((item) => [item.key, poseOf(item)]));
				gesture = {
					kind: "dragging",
					from: screen,
					fromWorld: screenToWorld(camera, screen),
					pointer: screen,
					moved: false,
					origins,
					collapseTo: !shift && wasSelected ? hit.key : null
				};
			}
			changed();
		},
		/**
		* Moves the selection above or below every other item, in the order it had. Returns the edit,
		* one patch of `z` per item, or null when nothing is selected or the selection is already there.
		*/
		restack(to) {
			const stack = [...items()].sort(stackOrder);
			const chosen = stack.filter((item) => selection.has(item.key));
			const end = to === "front" ? stack.slice(stack.length - chosen.length) : stack.slice(0, chosen.length);
			if (chosen.every((item, index) => end[index] === item)) return null;
			const zs = stack.map((item) => item.z);
			const placed = to === "front" ? zAbove(zs, chosen.length) : zBelow(zs, chosen.length);
			return patchEntry(chosen.map(({ key, z }) => ({
				key,
				z
			})), chosen.map(({ key }, index) => ({
				key,
				z: placed[index]
			})));
		},
		/** A press on a handle of the selection's frame: a resize handle, or `rotate`. */
		grab(handle, screen) {
			const chosen = selected();
			const frame = frameOf(chosen);
			if (!frame) return;
			const editing = {
				from: screen,
				fromWorld: screenToWorld(camera, screen),
				pointer: screen,
				moved: false,
				origins: new Map(chosen.map((item) => [item.key, poseOf(item)]))
			};
			gesture = handle === "rotate" ? {
				...editing,
				kind: "rotating",
				center: {
					x: frame.x,
					y: frame.y
				},
				snap: false
			} : {
				...editing,
				kind: "resizing",
				handle,
				frame
			};
			changed();
		},
		/** The pointer moved. `snap` is whether Shift is held, which snaps a rotate's angle. */
		move(screen, snap = false) {
			if (gesture.kind === "panning") {
				camera = panBy(camera, {
					x: gesture.last.x - screen.x,
					y: gesture.last.y - screen.y
				});
				gesture = {
					kind: "panning",
					last: screen
				};
				changed();
			} else if (gesture.kind !== "idle") {
				const moved = gesture.moved || Math.hypot(screen.x - gesture.from.x, screen.y - gesture.from.y) > 3;
				gesture = gesture.kind === "rotating" ? {
					...gesture,
					pointer: screen,
					moved,
					snap
				} : {
					...gesture,
					pointer: screen,
					moved
				};
				if (moved) changed();
			}
		},
		/**
		* Ends the gesture. Returns the edit to save when it changed items: one patch per changed item,
		* with only the fields its kind of gesture changes. A marquee changes only the selection.
		*/
		release() {
			const ended = gesture;
			const now = live();
			gesture = { kind: "idle" };
			if (ended.kind === "marquee") {
				const keys = ended.moved ? touching(items(), ended.fromWorld, screenToWorld(camera, ended.pointer)).map(({ key }) => key) : [];
				select([...ended.add && ended.moved ? selection : [], ...keys]);
				changed();
				return null;
			}
			if (now && ended.kind !== "idle" && ended.kind !== "panning") {
				const pick = savedFields[ended.kind];
				const edited = [...now].flatMap(([key, pose]) => {
					const fields = changedFields(pick(ended.origins.get(key)), pick(pose));
					return fields ? [{
						key,
						...fields
					}] : [];
				});
				if (edited.length > 0) {
					const entry = patchEntry(edited.map(({ key, from }) => ({
						key,
						...from
					})), edited.map(({ key, to }) => ({
						key,
						...to
					})));
					return {
						save: hold(entry.redo),
						entry
					};
				}
			}
			select(ended.kind === "dragging" && !ended.moved && ended.collapseTo !== null ? [ended.collapseTo] : selection);
			changed();
			return null;
		}
	};
}
// ../../packages/scene/src/index.ts
function worldToScreen(camera, world) {
	return {
		x: (world.x - camera.x) * camera.zoom,
		y: (world.y - camera.y) * camera.zoom
	};
}
function screenToWorld(camera, screen) {
	return {
		x: screen.x / camera.zoom + camera.x,
		y: screen.y / camera.zoom + camera.y
	};
}
// ../../packages/backend/confect/_generated/id.ts
var Id = (tableName) => GenericId.GenericId(tableName);
// ../../packages/backend/confect/collection.ts
var CollectionName = Schema.Trim.check(Schema.isNonEmpty(), Schema.isMaxLength(100));
var CollectionNotFound = class extends Schema.TaggedError()("CollectionNotFound", {}) {};
// ../../packages/backend/confect/canvasItem.ts
/** The fields of an item that an edit can change, whatever its kind. */
var itemTransform = {
	x: Schema.Finite,
	y: Schema.Finite,
	scale: Schema.Finite.check(Schema.isGreaterThan(0)),
	rotation: Schema.Finite,
	flipX: Schema.Boolean,
	flipY: Schema.Boolean,
	opacity: Schema.Finite.check(Schema.isBetween({
		minimum: 0,
		maximum: 1
	})),
	grayscale: Schema.Boolean,
	z: Schema.String.check(Schema.makeFilter(isZ, { expected: "a fractional index key" }))
};
var ItemKey = Schema.String.check(Schema.isNonEmpty(), Schema.isMaxLength(64));
/** The fields of a note that an edit can change. `width` and `height` are its box at scale 1. */
var noteFields = {
	text: Schema.String.check(Schema.isMaxLength(maxNoteText), Schema.makeFilter((text) => text.trim() !== "", { expected: "text that is not only spaces" })),
	color: Schema.Literals(noteColors),
	width: Schema.Finite.check(Schema.isGreaterThan(0)),
	height: Schema.Finite.check(Schema.isGreaterThan(0))
};
/**
* An image's or a note's group: the key of a group item on the same canvas. The item is in that
* group while the group is on the canvas. It keeps the key while the group is removed.
*/
var parent = Schema.optionalKey(ItemKey);
var deletedAt = Schema.optionalKey(Schema.Number);
var placedFields = {
	key: ItemKey,
	...itemTransform,
	parent,
	deletedAt
};
/** An image's `width` and `height` are its Ref's pixel size, so a client can hit-test with no join. */
var ImageItem = Schema.Struct({
	kind: Schema.Literal("image"),
	refId: Id("refs"),
	width: Schema.Int,
	height: Schema.Int,
	...placedFields
});
var NoteItem = Schema.Struct({
	kind: Schema.Literal("note"),
	...noteFields,
	...placedFields
});
/**
* A group has no place, size, or `z` of its own, and no parent. Its members are the images and
* notes whose `parent` is its key.
*/
var GroupItem = Schema.Struct({
	kind: Schema.Literal("group"),
	key: ItemKey,
	deletedAt
});
/** An item as a client sees it. */
var CanvasItem = Schema.Union([
	ImageItem,
	NoteItem,
	GroupItem
]);
[...Object.keys(itemTransform)], [...Object.keys(itemTransform), ...Object.keys(noteFields)];
// ../../packages/backend/confect/blob.ts
var Sha256 = Schema.String.check(Schema.isPattern(/^[0-9a-f]{64}$/)).pipe(Schema.brand("Sha256"));
var ImageMimeType = Schema.Literals([
	"image/png",
	"image/jpeg",
	"image/webp",
	"image/gif",
	"image/avif"
]);
var signedUrlSeconds = 3600;
var variantSpecs = {
	thumbnail: {
		maxEdge: 512,
		file: "512.webp"
	},
	display: {
		maxEdge: 2048,
		file: "2048.webp"
	}
};
var VariantRole = Schema.Literals(["thumbnail", "display"]);
var variantRoles = VariantRole.literals;
var ImageRole = Schema.Literals(["original", ...variantRoles]);
/** The size of a role's variant, or null when the original is small enough to serve in its place. */
function variantSize({ width, height }, role) {
	const { maxEdge } = variantSpecs[role];
	const longerEdge = Math.max(width, height);
	if (longerEdge <= maxEdge) return null;
	const scale = maxEdge / longerEdge;
	return {
		width: Math.max(1, Math.round(width * scale)),
		height: Math.max(1, Math.round(height * scale))
	};
}
var Variant = Schema.Struct({
	byteSize: Schema.Int,
	width: Schema.Int,
	height: Schema.Int
});
var Variants = Schema.Struct({
	thumbnail: Schema.optionalKey(Variant),
	display: Schema.optionalKey(Variant)
});
/** A ThumbHash in base64. A ThumbHash is at most 25 bytes. */
var ThumbHash = Schema.String.check(Schema.isPattern(/^[A-Za-z0-9+/]{4,36}={0,2}$/));
Context.Service()("confect/middleware/RequireWorkspace.spec/CurrentWorkspace");
var NotSignedIn = class extends Schema.TaggedError()("NotSignedIn", {}) {};
var RequireWorkspace = class extends MiddlewareSpec.MiddlewareSpec()("RequireWorkspace", {
	error: () => NotSignedIn,
	functionTypes: {
		query: true,
		mutation: true,
		action: true
	}
}) {};
// ../../packages/backend/confect/library.spec.ts
var Dimension = Schema.Int.check(Schema.isBetween({
	minimum: 1,
	maximum: 65535
}));
var variantSizeUpTo = (maxEdge) => {
	const Edge = Schema.Int.check(Schema.isBetween({
		minimum: 1,
		maximum: maxEdge
	}));
	return Schema.Struct({
		width: Edge,
		height: Edge
	});
};
var savedImage = {
	sha256: Sha256,
	fileName: FileName,
	width: Dimension,
	height: Dimension,
	thumbHash: ThumbHash
};
var SavedRef = Schema.Struct({
	refId: Id("refs"),
	duplicate: Schema.Boolean
});
/** One image of a set, as a gallery shows it. */
var GalleryItem = Schema.Struct({
	refId: Id("refs"),
	fileName: Schema.String,
	width: Schema.Int,
	height: Schema.Int,
	thumbHash: Schema.NullOr(Schema.String),
	savedAt: Schema.Number
});
/** An image in the trash, with the time it was deleted. */
var TrashedItem = Schema.Struct({
	...GalleryItem.fields,
	deletedAt: Schema.Number
});
var RefIds = Schema.Array(Id("refs")).check(Schema.isMaxLength(100));
/** The object is not in R2, or its bytes were purged while the save ran. */
var UploadNotFound = class extends Schema.TaggedError()("UploadNotFound", {}) {};
var UnsupportedImage = class extends Schema.TaggedError()("UnsupportedImage", {}) {};
var ImageTooLarge = class extends Schema.TaggedError()("ImageTooLarge", { maxBytes: Schema.Int }) {};
var RefNotFound = class extends Schema.TaggedError()("RefNotFound", {}) {};
var library_spec_default = GroupSpec.make().middleware(RequireWorkspace).addFunction(FunctionSpec.publicMutation({
	name: "prepareUpload",
	args: () => ({
		sha256: Sha256,
		roles: Schema.Array(VariantRole)
	}),
	returns: () => Schema.Array(Schema.Struct({
		role: ImageRole,
		url: Schema.String,
		headers: Schema.Record(Schema.String, Schema.String)
	}))
})).addFunction(FunctionSpec.publicAction({
	name: "save",
	args: () => ({
		...savedImage,
		variants: Schema.Struct({
			thumbnail: Schema.optionalKey(variantSizeUpTo(variantSpecs.thumbnail.maxEdge)),
			display: Schema.optionalKey(variantSizeUpTo(variantSpecs.display.maxEdge))
		}),
		collectionId: Schema.optionalKey(Id("collections"))
	}),
	returns: () => SavedRef,
	error: () => Schema.Union([
		UploadNotFound,
		UnsupportedImage,
		ImageTooLarge,
		CollectionNotFound
	])
})).addFunction(FunctionSpec.internalQuery({
	name: "uploadOf",
	args: () => ({ sha256: Sha256 }),
	returns: () => Schema.NullOr(Schema.Struct({ upload: Schema.optionalKey(Id("pendingUploads")) }))
})).addFunction(FunctionSpec.internalMutation({
	name: "record",
	args: () => ({
		...savedImage,
		byteSize: Schema.Int,
		mimeType: ImageMimeType,
		variants: Variants,
		upload: Schema.optionalKey(Id("pendingUploads")),
		collectionId: Schema.optionalKey(Id("collections"))
	}),
	returns: () => SavedRef,
	error: () => Schema.Union([CollectionNotFound, UploadNotFound])
})).addFunction(FunctionSpec.publicPaginatedQuery({
	name: "list",
	item: () => GalleryItem
})).addFunction(FunctionSpec.publicQuery({
	name: "filter",
	args: () => ({
		q: Schema.optionalKey(SearchQuery),
		tag: Schema.optionalKey(TagName),
		collectionId: Schema.optionalKey(Id("collections"))
	}),
	returns: () => Schema.Struct({
		items: Schema.Array(GalleryItem),
		more: Schema.Boolean
	}),
	error: () => CollectionNotFound
})).addFunction(FunctionSpec.publicMutation({
	name: "urls",
	args: () => ({
		refIds: RefIds,
		role: ImageRole
	}),
	returns: () => Schema.Array(Schema.Struct({
		refId: Id("refs"),
		url: Schema.String
	})),
	error: () => RefNotFound
})).addFunction(FunctionSpec.publicMutation({
	name: "remove",
	args: () => ({ refIds: RefIds }),
	returns: () => Schema.Null,
	error: () => RefNotFound
})).addFunction(FunctionSpec.publicMutation({
	name: "restore",
	args: () => ({ refIds: RefIds }),
	returns: () => Schema.Null,
	error: () => RefNotFound
})).addFunction(FunctionSpec.publicPaginatedQuery({
	name: "trash",
	item: () => TrashedItem
}));
// ../../packages/backend/confect/canvas.spec.ts
var Op = Schema.Union([
	Schema.Struct({
		op: Schema.Literal("patch"),
		key: ItemKey,
		fields: Schema.Struct({
			...itemTransform,
			...noteFields,
			parent: Schema.NullOr(ItemKey)
		}).mapFields(Struct.map(Schema.optionalKey))
	}),
	Schema.Struct({
		op: Schema.Literal("remove"),
		key: ItemKey
	}),
	Schema.Struct({
		op: Schema.Literal("add"),
		refId: Id("refs"),
		x: itemTransform.x,
		y: itemTransform.y,
		z: Schema.optionalKey(itemTransform.z)
	}),
	Schema.Struct({
		op: Schema.Literal("addNote"),
		key: ItemKey,
		x: itemTransform.x,
		y: itemTransform.y,
		scale: itemTransform.scale,
		rotation: itemTransform.rotation,
		z: Schema.optionalKey(itemTransform.z),
		...noteFields
	}),
	Schema.Struct({
		op: Schema.Literal("addGroup"),
		key: ItemKey
	})
]);
var CanvasNotFound = class extends Schema.TaggedError()("CanvasNotFound", {}) {};
var ItemNotFound = class extends Schema.TaggedError()("ItemNotFound", { key: Schema.String }) {};
/** A note's or a group's key that a live item, or a removed item of another kind, already has. */
var KeyTaken = class extends Schema.TaggedError()("KeyTaken", { key: Schema.String }) {};
/** A patch of a field that the item's kind does not have, such as a note's text on an image. */
var FieldNotOnItem = class extends Schema.TaggedError()("FieldNotOnItem", {
	key: Schema.String,
	field: Schema.String
}) {};
/** A `parent` that names no group of the canvas, live or removed. */
var GroupNotFound = class extends Schema.TaggedError()("GroupNotFound", { key: Schema.String }) {};
var canvas_spec_default = GroupSpec.make().middleware(RequireWorkspace).addFunction(FunctionSpec.publicMutation({
	name: "open",
	args: () => ({
		collectionId: Schema.optionalKey(Id("collections")),
		placeRemoved: Schema.optionalKey(Schema.Boolean)
	}),
	returns: () => Schema.Struct({
		canvasId: Id("canvases"),
		rev: Schema.Int,
		items: Schema.Array(CanvasItem),
		placed: Schema.Int,
		removed: Schema.Int
	}),
	error: () => CollectionNotFound
})).addFunction(FunctionSpec.publicQuery({
	name: "changes",
	args: () => ({
		canvasId: Id("canvases"),
		rev: Schema.Int
	}),
	returns: () => Schema.Struct({
		rev: Schema.Int,
		items: Schema.Array(CanvasItem)
	}),
	error: () => CanvasNotFound
})).addFunction(FunctionSpec.publicMutation({
	name: "apply",
	args: () => ({
		canvasId: Id("canvases"),
		ops: Schema.Array(Op).check(Schema.isMinLength(1), Schema.isMaxLength(maxOpsPerCall))
	}),
	returns: () => Schema.Int,
	error: () => Schema.Union([
		CanvasNotFound,
		ItemNotFound,
		RefNotFound,
		KeyTaken,
		FieldNotOnItem,
		GroupNotFound
	])
}));
// ../../packages/backend/confect/collections.spec.ts
var collections_spec_default = GroupSpec.make().middleware(RequireWorkspace).addFunction(FunctionSpec.publicMutation({
	name: "create",
	args: () => ({ name: CollectionName }),
	returns: () => Id("collections")
})).addFunction(FunctionSpec.publicQuery({
	name: "list",
	returns: () => Schema.Array(Schema.Struct({
		collectionId: Id("collections"),
		name: Schema.String
	}))
})).addFunction(FunctionSpec.publicMutation({
	name: "rename",
	args: () => ({
		collectionId: Id("collections"),
		name: CollectionName
	}),
	returns: () => Schema.Null,
	error: () => CollectionNotFound
})).addFunction(FunctionSpec.publicMutation({
	name: "addRefs",
	args: () => ({
		collectionId: Id("collections"),
		refIds: RefIds
	}),
	returns: () => Schema.Null,
	error: () => Schema.Union([CollectionNotFound, RefNotFound])
})).addFunction(FunctionSpec.publicMutation({
	name: "removeRefs",
	args: () => ({
		collectionId: Id("collections"),
		refIds: RefIds
	}),
	returns: () => Schema.Null,
	error: () => CollectionNotFound
})).addFunction(FunctionSpec.publicPaginatedQuery({
	name: "refs",
	args: () => ({ collectionId: Id("collections") }),
	item: () => GalleryItem,
	error: () => CollectionNotFound
}));
// ../../packages/backend/confect/ref.spec.ts
/** One image with everything its page shows. */
var RefDetails = Schema.Struct({
	fileName: Schema.String,
	note: Schema.NullOr(Schema.String),
	sourceUrl: Schema.NullOr(Schema.String),
	tags: Schema.Array(Schema.String),
	width: Schema.Int,
	height: Schema.Int,
	byteSize: Schema.Int,
	mimeType: ImageMimeType,
	savedAt: Schema.Number,
	deletedAt: Schema.NullOr(Schema.Number),
	collections: Schema.Array(Schema.Struct({
		collectionId: Id("collections"),
		name: Schema.String
	}))
});
var tagChange = () => ({
	refId: Id("refs"),
	names: TagNames
});
var ref_spec_default = GroupSpec.make().middleware(RequireWorkspace).addFunction(FunctionSpec.publicQuery({
	name: "get",
	args: () => ({ refId: Id("refs") }),
	returns: () => RefDetails,
	error: () => RefNotFound
})).addFunction(FunctionSpec.publicMutation({
	name: "update",
	args: () => ({
		refId: Id("refs"),
		fileName: Schema.optionalKey(FileName),
		note: Schema.optionalKey(Schema.NullOr(Note)),
		sourceUrl: Schema.optionalKey(Schema.NullOr(SourceUrl))
	}),
	returns: () => Schema.Null,
	error: () => RefNotFound
})).addFunction(FunctionSpec.publicMutation({
	name: "addTags",
	args: tagChange,
	returns: () => Schema.Null,
	error: () => RefNotFound
})).addFunction(FunctionSpec.publicMutation({
	name: "removeTags",
	args: tagChange,
	returns: () => Schema.Null,
	error: () => RefNotFound
})).addFunction(FunctionSpec.publicQuery({
	name: "tags",
	returns: () => Schema.Array(Schema.String)
}));
// ../../packages/backend/confect/search.spec.ts
var search_spec_default = GroupSpec.make().addFunction(FunctionSpec.internalMutation({
	name: "backfill",
	args: () => ({ cursor: Schema.optionalKey(Schema.String) }),
	returns: () => Schema.Struct({
		filled: Schema.Int,
		isDone: Schema.Boolean
	})
}));
// ../../packages/backend/confect/session.spec.ts
var session_spec_default = GroupSpec.make().addFunction(FunctionSpec.convexPublicMutation()("signOut")).addFunction(FunctionSpec.convexPublicMutation()("refreshSession")).addFunction(FunctionSpec.convexPublicQuery()("isAuthenticated")).addFunction(FunctionSpec.convexPublicMutation()("startSignInWithUsernamePasskey")).addFunction(FunctionSpec.convexPublicMutation()("startAutofillSignInWithUsernamePasskey")).addFunction(FunctionSpec.convexPublicMutation()("finishSignUpWithUsernamePasskey")).addFunction(FunctionSpec.convexPublicMutation()("finishSignInWithUsernamePasskey"));
// ../../packages/backend/confect/trash.spec.ts
/**
* A check's clock: the time to treat as now, and the one workspace the call may touch. Without it
* a call reads the real clock and covers every workspace, so a pretend time never reaches another
* workspace's data.
*/
var args = () => ({ pretend: Schema.optionalKey(Schema.Struct({
	workspaceId: Id("workspaces"),
	now: Schema.Number
})) });
var trash_spec_default = GroupSpec.make().addFunction(FunctionSpec.internalMutation({
	name: "purgeBatch",
	args,
	returns: () => Schema.Struct({
		purged: Schema.Int,
		more: Schema.Boolean
	})
})).addFunction(FunctionSpec.internalAction({
	name: "purge",
	args,
	returns: () => Schema.Int
})).addFunction(FunctionSpec.internalMutation({
	name: "sweepBatch",
	args,
	returns: () => Schema.Struct({
		sweeping: Schema.Array(Schema.Struct({
			orphanId: Id("orphans"),
			keys: Schema.Array(Schema.String)
		})),
		more: Schema.Boolean
	})
})).addFunction(FunctionSpec.internalMutation({
	name: "sweepDone",
	args: () => ({ orphanIds: Schema.Array(Id("orphans")) }),
	returns: () => Schema.Null
})).addFunction(FunctionSpec.internalAction({
	name: "sweep",
	args,
	returns: () => Schema.Struct({
		swept: Schema.Int,
		deleted: Schema.Int
	})
}));
// ../../packages/backend/confect/users.spec.ts
var users_spec_default = GroupSpec.make().addFunction(FunctionSpec.internalMutation({
	name: "createUser",
	args: () => ({ method: Schema.Struct({
		name: Schema.Literal("usernamePasskey"),
		profile: Schema.Struct({})
	}) }),
	returns: () => Id("users")
})).addFunction(FunctionSpec.publicQuery({
	name: "whoAmI",
	args: () => ({ greeting: Schema.String.check(Schema.isNonEmpty(), Schema.isMaxLength(20)) }),
	returns: () => Schema.Struct({
		userId: Id("users"),
		username: Schema.NullOr(Schema.String),
		message: Schema.String
	})
}).middleware(RequireWorkspace));
// ../../packages/backend/confect/workspaces.spec.ts
var workspaces_spec_default = GroupSpec.make().addFunction(FunctionSpec.internalQuery({
	name: "current",
	returns: () => Schema.Struct({
		userId: Id("users"),
		workspaceId: Id("workspaces")
	})
}).middleware(RequireWorkspace));
// ../../packages/backend/confect/_generated/spec.ts
var spec = Spec.fromGroups({
	["canvas"]: canvas_spec_default,
	["collections"]: collections_spec_default,
	["library"]: library_spec_default,
	["ref"]: ref_spec_default,
	["search"]: search_spec_default,
	["session"]: session_spec_default,
	["trash"]: trash_spec_default,
	["users"]: users_spec_default,
	["workspaces"]: workspaces_spec_default
});
// ../../packages/backend/confect/_generated/refs.ts
var refs = Refs.make(spec);
export { itemsInView as A, createHistory as C, removalEntry as D, patchEntry as E, SourceUrl as F, TagName as I, FileName as M, Note as N, ungroupEntry as O, SearchQuery as P, callsOf as S, noteEntry as T, topLeftOf as _, variantSize as a, topmostAt as b, worldToScreen as c, centerFrom as d, maxNoteText as f, noteType as g, noteTextureSize as h, variantRoles as i, zAbove as j, imageRole as k, createSceneStore as l, noteColors as m, Sha256 as n, CollectionName as o, noteBox as p, signedUrlSeconds as r, screenToWorld as s, refs as t, handles as u, wrapNote as v, groupEntry as w, addEntry as x, stackOrder as y };
