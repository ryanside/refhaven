import { n as __exportAll } from "./rolldown-runtime-DYf_mQCB.js";
import { A as itemsInView, C as createHistory, D as removalEntry, E as patchEntry, O as ungroupEntry, S as callsOf, T as noteEntry, _ as topLeftOf, a as variantSize, b as topmostAt, c as worldToScreen, d as centerFrom, f as maxNoteText, g as noteType, h as noteTextureSize, i as variantRoles, j as zAbove, k as imageRole, l as createSceneStore, m as noteColors, n as Sha256, p as noteBox, s as screenToWorld, t as refs, u as handles, v as wrapNote, w as groupEntry, x as addEntry, y as stackOrder } from "./refs-bxeMkS45.js";
import { b as cn, t as Input, y as Button } from "./input-DYLvaF5Z.js";
import { t as Label } from "./label-RWqF8EY5.js";
import { $ as Rectangle, B as Color, C as ViewContainer, D as InstructionSet, G as TextureSource, H as Texture, J as deprecation, K as definedProps, L as BigPool, M as getGlobalBounds, N as boundsPool, O as getLocalBounds, P as matrixPool, Q as uid, S as Sprite, V as Bounds, W as BufferImageSource, Y as v8_0_0, Z as v8_3_4, _ as createIdFromString, at as extensions, b as CanvasSource, c as Shader, d as BindGroup, et as groupD8, f as UniformGroup, h as GlProgram, i as BufferUsage, it as ExtensionType, j as multiplyHexColors, k as bgr2rgb, l as ShaderOverrides, m as getAttributeInfoFromFormat, n as Geometry, nt as Point, o as STATE_BITS, q as isIntegerFormat, r as Buffer, rt as eventemitter3_default, s as State, t as CanvasPool, tt as Matrix, u as RendererType, v as Ticker, w as Container, x as DOMAdapter, y as UPDATE_PRIORITY, z as warn } from "./CanvasPool-ZFk7mkny.js";
import { n as canUseNewCanvasBlendModes, r as ImageSource, t as canvasUtils } from "./canvasUtils-DpS0kDaP.js";
import { C as STENCIL_MODES, D as CLEAR, E as AbstractRenderer, S as checkMaxIfStatementsInShader, T as ApplicationInitHook, _ as generateTextureBatchBitGl, a as SpritePipe, b as compileHighShaderGlProgram, c as AlphaMaskPipe, d as GCManagedHash, f as DefaultBatcher, g as generateTextureBatchBit, h as roundPixelsBitGl, i as BlendModePipe, l as BatcherPipe, m as roundPixelsBit, n as SharedRenderPipes, o as RenderGroupPipe, p as getBatchSamplersUniformGroup, r as SharedSystems, s as CustomRenderPipe, t as RenderTargetSystem, u as color32BitToUniform, v as colorBit, w as fastCopy, x as compileHighShaderGpuProgram, y as colorBitGl } from "./RenderTargetSystem-CPzD-oiM.js";
import { t as getTextureBatchBindGroup } from "./getTextureBatchBindGroup-OM6gFDEm.js";
import { a as compileBufferSync, c as GpuStencilModesToPixi, d as textureBitGl, f as localUniformBit, i as uboSyncFunctionsWGSL, l as ensureAttributes, m as localUniformBitGroup2, n as BufferResource, o as uniformParsers, p as localUniformBitGl, r as uboSyncFunctionsSTD40, s as UboSystem, t as getTexelRangeRects, u as textureBit } from "./getTexelRangeRects-FJcBYfwv.js";
import { t as usableForMs } from "./use-ref-urls-Bho6LXsa.js";
import { t as Cards } from "./gallery-BGajmXWJ.js";
import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react";
import { Link, useNavigate } from "@tanstack/react-router";
import { Fragment, jsx, jsxs } from "react/jsx-runtime";
import * as Schema from "effect/Schema";
import { QueryResult, useAction, useMutation, useQuery } from "@confect/react";
import { HugeiconsIcon } from "@hugeicons/react";
import { UnfoldMoreIcon } from "@hugeicons/core-free-icons";
import * as Result from "effect/Result";
import { useHotkeys } from "@tanstack/react-hotkeys";
import { rgbaToThumbHash } from "thumbhash";
import { useDebouncer } from "@tanstack/react-pacer";
// ../../packages/ui/src/components/native-select.tsx
function NativeSelect({ className, size = "default", ...props }) {
	return /* @__PURE__ */ jsxs("div", {
		className: cn("group/native-select relative w-fit has-[select:disabled]:opacity-50", className),
		"data-slot": "native-select-wrapper",
		"data-size": size,
		children: [/* @__PURE__ */ jsx("select", {
			"data-slot": "native-select",
			"data-size": size,
			className: "h-9 w-full min-w-0 appearance-none rounded-3xl border border-transparent bg-input/50 py-1 pr-8 pl-3 text-sm transition-[color,box-shadow,background-color] outline-none select-none selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/30 disabled:pointer-events-none disabled:cursor-not-allowed aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 data-[size=sm]:h-8 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40",
			...props
		}), /* @__PURE__ */ jsx(HugeiconsIcon, {
			icon: UnfoldMoreIcon,
			strokeWidth: 2,
			className: "pointer-events-none absolute top-1/2 right-2.5 size-4 -translate-y-1/2 text-muted-foreground select-none",
			"aria-hidden": "true",
			"data-slot": "native-select-icon"
		})]
	});
}
function NativeSelectOption({ className, ...props }) {
	return /* @__PURE__ */ jsx("option", {
		"data-slot": "native-select-option",
		className: cn("bg-[Canvas] text-[CanvasText]", className),
		...props
	});
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/environment-browser/browserExt.mjs
var browserExt = {
	extension: {
		type: ExtensionType.Environment,
		name: "browser",
		priority: -1
	},
	test: () => true,
	load: async () => {
		await import("./browserAll-B8XvtsXn.js");
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/environment-webworker/webworkerExt.mjs
var webworkerExt = {
	extension: {
		type: ExtensionType.Environment,
		name: "webworker",
		priority: 0
	},
	test: () => typeof self !== "undefined" && self.WorkerGlobalScope !== void 0,
	load: async () => {
		await import("./webworkerAll-h0nNGHvj.js");
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/mask/utils/addMaskBounds.mjs
var tempBounds = new Bounds();
function addMaskBounds(mask, bounds, skipUpdateTransform) {
	const boundsToMask = tempBounds;
	mask.measurable = true;
	getGlobalBounds(mask, skipUpdateTransform, boundsToMask);
	bounds.addBoundsMask(boundsToMask);
	mask.measurable = false;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/mask/utils/addMaskLocalBounds.mjs
function addMaskLocalBounds(mask, bounds, localRoot) {
	const boundsToMask = boundsPool.get();
	mask.measurable = true;
	const tempMatrix = matrixPool.get().identity();
	const relativeMask = getMatrixRelativeToParent(mask, localRoot, tempMatrix);
	getLocalBounds(mask, boundsToMask, relativeMask);
	mask.measurable = false;
	bounds.addBoundsMask(boundsToMask);
	matrixPool.return(tempMatrix);
	boundsPool.return(boundsToMask);
}
function getMatrixRelativeToParent(target, root, matrix) {
	if (!target) {
		warn("Mask bounds, renderable is not inside the root container");
		return matrix;
	}
	if (target !== root) {
		getMatrixRelativeToParent(target.parent, root, matrix);
		target.updateLocalTransform();
		matrix.append(target.localTransform);
	}
	return matrix;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/mask/alpha/AlphaMask.mjs
var AlphaMask = class {
	constructor(options) {
		this.priority = 0;
		this.inverse = false;
		this.channel = "red";
		this.pipe = "alphaMask";
		if (options?.mask) this.init(options.mask);
	}
	init(mask) {
		this.mask = mask;
		this.renderMaskToTexture = !(mask instanceof Sprite);
		this.mask.renderable = this.renderMaskToTexture;
		this.mask.includeInBuild = !this.renderMaskToTexture;
		this.mask.measurable = false;
	}
	reset() {
		if (this.mask === null) return;
		this.mask.measurable = true;
		this.mask = null;
	}
	addBounds(bounds, skipUpdateTransform) {
		if (!this.inverse) addMaskBounds(this.mask, bounds, skipUpdateTransform);
	}
	addLocalBounds(bounds, localRoot) {
		addMaskLocalBounds(this.mask, bounds, localRoot);
	}
	containsPoint(point, hitTestFn) {
		const mask = this.mask;
		return hitTestFn(mask, point);
	}
	destroy() {
		this.reset();
	}
	static test(mask) {
		return mask instanceof Sprite;
	}
};
AlphaMask.extension = ExtensionType.MaskEffect;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/mask/color/ColorMask.mjs
var ColorMask = class {
	constructor(options) {
		this.priority = 0;
		this.pipe = "colorMask";
		if (options?.mask) this.init(options.mask);
	}
	init(mask) {
		this.mask = mask;
	}
	destroy() {}
	static test(mask) {
		return typeof mask === "number";
	}
};
ColorMask.extension = ExtensionType.MaskEffect;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/mask/stencil/StencilMask.mjs
var StencilMask = class {
	constructor(options) {
		this.priority = 0;
		this.pipe = "stencilMask";
		if (options?.mask) this.init(options.mask);
	}
	init(mask) {
		this.mask = mask;
		this.mask.includeInBuild = false;
		this.mask.measurable = false;
	}
	reset() {
		if (this.mask === null) return;
		this.mask.measurable = true;
		this.mask.includeInBuild = true;
		this.mask = null;
	}
	addBounds(bounds, skipUpdateTransform) {
		addMaskBounds(this.mask, bounds, skipUpdateTransform);
	}
	addLocalBounds(bounds, localRoot) {
		addMaskLocalBounds(this.mask, bounds, localRoot);
	}
	containsPoint(point, hitTestFn) {
		const mask = this.mask;
		return hitTestFn(mask, point);
	}
	destroy() {
		this.reset();
	}
	static test(mask) {
		return mask instanceof Container;
	}
};
StencilMask.extension = ExtensionType.MaskEffect;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/utils/browser/detectVideoAlphaMode.mjs
var promise;
async function detectVideoAlphaMode() {
	promise ?? (promise = (async () => {
		const gl = DOMAdapter.get().createCanvas(1, 1).getContext("webgl");
		if (!gl) return "premultiply-alpha-on-upload";
		const video = await new Promise((resolve) => {
			const video2 = document.createElement("video");
			video2.onloadeddata = () => resolve(video2);
			video2.onerror = () => resolve(null);
			video2.autoplay = false;
			video2.crossOrigin = "anonymous";
			video2.preload = "auto";
			video2.src = "data:video/webm;base64,GkXfo59ChoEBQveBAULygQRC84EIQoKEd2VibUKHgQJChYECGFOAZwEAAAAAAAHTEU2bdLpNu4tTq4QVSalmU6yBoU27i1OrhBZUrmtTrIHGTbuMU6uEElTDZ1OsggEXTbuMU6uEHFO7a1OsggG97AEAAAAAAABZAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAVSalmoCrXsYMPQkBNgIRMYXZmV0GETGF2ZkSJiEBEAAAAAAAAFlSua8yuAQAAAAAAAEPXgQFzxYgAAAAAAAAAAZyBACK1nIN1bmSIgQCGhVZfVlA5g4EBI+ODhAJiWgDglLCBArqBApqBAlPAgQFVsIRVuYEBElTDZ9Vzc9JjwItjxYgAAAAAAAAAAWfInEWjh0VOQ09ERVJEh49MYXZjIGxpYnZweC12cDlnyKJFo4hEVVJBVElPTkSHlDAwOjAwOjAwLjA0MDAwMDAwMAAAH0O2dcfngQCgwqGggQAAAIJJg0IAABAAFgA4JBwYSgAAICAAEb///4r+AAB1oZ2mm+6BAaWWgkmDQgAAEAAWADgkHBhKAAAgIABIQBxTu2uRu4+zgQC3iveBAfGCAXHwgQM=";
			video2.load();
		});
		if (!video) return "premultiply-alpha-on-upload";
		const texture = gl.createTexture();
		gl.bindTexture(gl.TEXTURE_2D, texture);
		const framebuffer = gl.createFramebuffer();
		gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
		gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
		gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
		gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
		gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, video);
		const pixel = /* @__PURE__ */ new Uint8Array(4);
		gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
		gl.deleteFramebuffer(framebuffer);
		gl.deleteTexture(texture);
		gl.getExtension("WEBGL_lose_context")?.loseContext();
		return pixel[0] <= pixel[3] ? "premultiplied-alpha" : "premultiply-alpha-on-upload";
	})());
	return promise;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/shared/texture/sources/VideoSource.mjs
var _VideoSource = class _VideoSource extends TextureSource {
	constructor(options) {
		super(options);
		/** Whether or not the video is ready to play. */
		this.isReady = false;
		/** The upload method for this texture. */
		this.uploadMethodId = "video";
		options = {
			..._VideoSource.defaultOptions,
			...options
		};
		this._autoUpdate = true;
		this._isConnectedToTicker = false;
		this._updateFPS = options.updateFPS || 0;
		this._msToNextUpdate = 0;
		this.autoPlay = options.autoPlay !== false;
		this.alphaMode = options.alphaMode ?? "premultiply-alpha-on-upload";
		this._videoFrameRequestCallback = this._videoFrameRequestCallback.bind(this);
		this._videoFrameRequestCallbackHandle = null;
		this._load = null;
		this._resolve = null;
		this._reject = null;
		this._onCanPlay = this._onCanPlay.bind(this);
		this._onCanPlayThrough = this._onCanPlayThrough.bind(this);
		this._onError = this._onError.bind(this);
		this._onPlayStart = this._onPlayStart.bind(this);
		this._onPlayStop = this._onPlayStop.bind(this);
		this._onSeeked = this._onSeeked.bind(this);
		this._onLoadedMetadata = this._onLoadedMetadata.bind(this);
		if (options.autoLoad !== false) this.load();
	}
	/** Update the video frame if the source is not destroyed and meets certain conditions. */
	updateFrame() {
		if (this.destroyed) return;
		if (this._updateFPS) {
			const elapsedMS = Ticker.shared.elapsedMS * this.resource.playbackRate;
			this._msToNextUpdate = Math.floor(this._msToNextUpdate - elapsedMS);
		}
		if (!this._updateFPS || this._msToNextUpdate <= 0) this._msToNextUpdate = this._updateFPS ? Math.floor(1e3 / this._updateFPS) : 0;
		if (this.isValid) this.update();
	}
	/** Callback to update the video frame and potentially request the next frame update. */
	_videoFrameRequestCallback() {
		this.updateFrame();
		if (this.destroyed) this._videoFrameRequestCallbackHandle = null;
		else this._videoFrameRequestCallbackHandle = this.resource.requestVideoFrameCallback(this._videoFrameRequestCallback);
	}
	/**
	* Checks if the resource has valid dimensions.
	* @returns {boolean} True if width and height are set, otherwise false.
	*/
	get isValid() {
		return !!this.resource.videoWidth && !!this.resource.videoHeight;
	}
	/**
	* Start preloading the video resource.
	* @returns {Promise<this>} Handle the validate event
	*/
	async load() {
		if (this._load) return this._load;
		const source = this.resource;
		const options = this.options;
		if ((source.readyState === source.HAVE_ENOUGH_DATA || source.readyState === source.HAVE_FUTURE_DATA) && source.width && source.height) source.complete = true;
		source.addEventListener("play", this._onPlayStart);
		source.addEventListener("pause", this._onPlayStop);
		source.addEventListener("seeked", this._onSeeked);
		if (!this._isSourceReady()) {
			if (!options.preload) source.addEventListener("canplay", this._onCanPlay);
			source.addEventListener("canplaythrough", this._onCanPlayThrough);
			source.addEventListener("error", this._onError, true);
		} else this._mediaReady();
		if (!this.isValid) source.addEventListener("loadedmetadata", this._onLoadedMetadata);
		this.alphaMode = await detectVideoAlphaMode();
		this._load = new Promise((resolve, reject) => {
			if (this.isValid) resolve(this);
			else {
				this._resolve = resolve;
				this._reject = reject;
				if (options.preloadTimeoutMs !== void 0) this._preloadTimeout = setTimeout(() => {
					this._onError(new ErrorEvent(`Preload exceeded timeout of ${options.preloadTimeoutMs}ms`));
				});
				source.load();
			}
		});
		return this._load;
	}
	/**
	* Handle video error events.
	* @param event - The error event
	*/
	_onError(event) {
		this.resource.removeEventListener("error", this._onError, true);
		this.emit("error", event);
		if (this._reject) {
			this._reject(event);
			this._reject = null;
			this._resolve = null;
		}
	}
	/**
	* Checks if the underlying source is playing.
	* @returns True if playing.
	*/
	_isSourcePlaying() {
		const source = this.resource;
		return !source.paused && !source.ended;
	}
	/**
	* Checks if the underlying source is ready for playing.
	* @returns True if ready.
	*/
	_isSourceReady() {
		return this.resource.readyState > 2;
	}
	/** Runs the update loop when the video is ready to play. */
	_onPlayStart() {
		this._configureAutoUpdate();
	}
	/** Stops the update loop when a pause event is triggered. */
	_onPlayStop() {
		this._configureAutoUpdate();
	}
	/** Handles behavior when the video completes seeking to the current playback position. */
	_onSeeked() {
		if (this._autoUpdate && !this._isSourcePlaying()) {
			this._msToNextUpdate = 0;
			this.updateFrame();
			this._msToNextUpdate = 0;
		}
	}
	/** When intrinsic size becomes known after play / canplay (common with MediaStream). */
	_onLoadedMetadata() {
		if (!this.isValid) return;
		this._mediaReady();
	}
	_onCanPlay() {
		this.resource.removeEventListener("canplay", this._onCanPlay);
		this._mediaReady();
	}
	_onCanPlayThrough() {
		this.resource.removeEventListener("canplaythrough", this._onCanPlayThrough);
		if (this._preloadTimeout) {
			clearTimeout(this._preloadTimeout);
			this._preloadTimeout = void 0;
		}
		this._mediaReady();
	}
	/** Fired when the video is loaded and ready to play. */
	_mediaReady() {
		const source = this.resource;
		if (this.isValid) {
			this.isReady = true;
			this.resize(source.videoWidth, source.videoHeight);
		}
		this._msToNextUpdate = 0;
		this.updateFrame();
		this._msToNextUpdate = 0;
		if (this._resolve && this.isValid) {
			this._resolve(this);
			this._resolve = null;
			this._reject = null;
		}
		if (this._isSourcePlaying()) this._onPlayStart();
		else if (this.autoPlay) this.resource.play();
	}
	/** Cleans up resources and event listeners associated with this texture. */
	destroy() {
		this._configureAutoUpdate();
		const source = this.resource;
		if (source) {
			source.removeEventListener("play", this._onPlayStart);
			source.removeEventListener("pause", this._onPlayStop);
			source.removeEventListener("seeked", this._onSeeked);
			source.removeEventListener("canplay", this._onCanPlay);
			source.removeEventListener("canplaythrough", this._onCanPlayThrough);
			source.removeEventListener("loadedmetadata", this._onLoadedMetadata);
			source.removeEventListener("error", this._onError, true);
			source.pause();
			source.src = "";
			source.load();
		}
		super.destroy();
	}
	/** Should the base texture automatically update itself, set to true by default. */
	get autoUpdate() {
		return this._autoUpdate;
	}
	set autoUpdate(value) {
		if (value !== this._autoUpdate) {
			this._autoUpdate = value;
			this._configureAutoUpdate();
		}
	}
	/**
	* How many times a second to update the texture from the video.
	* Leave at 0 to update at every render.
	* A lower fps can help performance, as updating the texture at 60fps on a 30ps video may not be efficient.
	*/
	get updateFPS() {
		return this._updateFPS;
	}
	set updateFPS(value) {
		if (value !== this._updateFPS) {
			this._updateFPS = value;
			this._configureAutoUpdate();
		}
	}
	/**
	* Configures the updating mechanism based on the current state and settings.
	*
	* This method decides between using the browser's native video frame callback or a custom ticker
	* for updating the video frame. It ensures optimal performance and responsiveness
	* based on the video's state, playback status, and the desired frames-per-second setting.
	*
	* - If `_autoUpdate` is enabled and the video source is playing:
	*   - It will prefer the native video frame callback if available and no specific FPS is set.
	*   - Otherwise, it will use a custom ticker for manual updates.
	* - If `_autoUpdate` is disabled or the video isn't playing, any active update mechanisms are halted.
	*/
	_configureAutoUpdate() {
		if (this._autoUpdate && this._isSourcePlaying()) {
			if (!this._updateFPS && this.resource.requestVideoFrameCallback) {
				if (this._isConnectedToTicker) {
					Ticker.shared.remove(this.updateFrame, this);
					this._isConnectedToTicker = false;
					this._msToNextUpdate = 0;
				}
				if (this._videoFrameRequestCallbackHandle === null) this._videoFrameRequestCallbackHandle = this.resource.requestVideoFrameCallback(this._videoFrameRequestCallback);
			} else {
				if (this._videoFrameRequestCallbackHandle !== null) {
					this.resource.cancelVideoFrameCallback(this._videoFrameRequestCallbackHandle);
					this._videoFrameRequestCallbackHandle = null;
				}
				if (!this._isConnectedToTicker) {
					Ticker.shared.add(this.updateFrame, this);
					this._isConnectedToTicker = true;
					this._msToNextUpdate = 0;
				}
			}
		} else {
			if (this._videoFrameRequestCallbackHandle !== null) {
				this.resource.cancelVideoFrameCallback(this._videoFrameRequestCallbackHandle);
				this._videoFrameRequestCallbackHandle = null;
			}
			if (this._isConnectedToTicker) {
				Ticker.shared.remove(this.updateFrame, this);
				this._isConnectedToTicker = false;
				this._msToNextUpdate = 0;
			}
		}
	}
	static test(resource) {
		return globalThis.HTMLVideoElement && resource instanceof HTMLVideoElement;
	}
};
_VideoSource.extension = ExtensionType.TextureSource;
/** The default options for video sources. */
_VideoSource.defaultOptions = {
	...TextureSource.defaultOptions,
	/** If true, the video will start loading immediately. */
	autoLoad: true,
	/** If true, the video will start playing as soon as it is loaded. */
	autoPlay: true,
	/** The number of times a second to update the texture from the video. Leave at 0 to update at every render. */
	updateFPS: 0,
	/** If true, the video will be loaded with the `crossorigin` attribute. */
	crossorigin: true,
	/** If true, the video will loop when it ends. */
	loop: false,
	/** If true, the video will be muted. */
	muted: true,
	/** If true, the video will play inline. */
	playsinline: true,
	/** If true, the video will be preloaded. */
	preload: false
};
/**
* Map of video MIME types that can't be directly derived from file extensions.
* @readonly
*/
_VideoSource.MIME_TYPES = {
	ogv: "video/ogg",
	mov: "video/quicktime",
	m4v: "video/mp4"
};
var VideoSource = _VideoSource;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/assets/utils/convertToList.mjs
var convertToList = (input, transform, forceTransform = false) => {
	if (!Array.isArray(input)) input = [input];
	if (!transform) return input;
	return input.map((item) => {
		if (typeof item === "string" || forceTransform) return transform(item);
		return item;
	});
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/assets/cache/Cache.mjs
var CacheClass = class {
	constructor() {
		this._parsers = [];
		this._cache = /* @__PURE__ */ new Map();
		this._cacheMap = /* @__PURE__ */ new Map();
	}
	/** Clear all entries. */
	reset() {
		this._cacheMap.clear();
		this._cache.clear();
	}
	/**
	* Check if the key exists
	* @param key - The key to check
	*/
	has(key) {
		return this._cache.has(key);
	}
	/**
	* Fetch entry by key
	* @param key - The key of the entry to get
	*/
	get(key) {
		const result = this._cache.get(key);
		if (!result) warn(`[Assets] Asset id ${key} was not found in the Cache`);
		return result;
	}
	/**
	* Set a value by key or keys name
	* @param key - The key or keys to set
	* @param value - The value to store in the cache or from which cacheable assets will be derived.
	*/
	set(key, value) {
		const keys = convertToList(key);
		let cacheableAssets;
		for (let i = 0; i < this.parsers.length; i++) {
			const parser = this.parsers[i];
			if (parser.test(value)) {
				cacheableAssets = parser.getCacheableAssets(keys, value);
				break;
			}
		}
		const cacheableMap = new Map(Object.entries(cacheableAssets || {}));
		if (!cacheableAssets) keys.forEach((key2) => {
			cacheableMap.set(key2, value);
		});
		const cacheKeys = [...cacheableMap.keys()];
		const cachedAssets = {
			cacheKeys,
			keys
		};
		keys.forEach((key2) => {
			this._cacheMap.set(key2, cachedAssets);
		});
		cacheKeys.forEach((key2) => {
			const val = cacheableAssets ? cacheableAssets[key2] : value;
			if (this._cache.has(key2) && this._cache.get(key2) !== val) warn("[Cache] already has key:", key2);
			this._cache.set(key2, cacheableMap.get(key2));
		});
	}
	/**
	* Remove entry by key
	*
	* This function will also remove any associated alias from the cache also.
	* @param key - The key of the entry to remove
	*/
	remove(key) {
		if (!this._cacheMap.has(key)) {
			warn(`[Assets] Asset id ${key} was not found in the Cache`);
			return;
		}
		const cacheMap = this._cacheMap.get(key);
		cacheMap.cacheKeys.forEach((key2) => {
			this._cache.delete(key2);
		});
		cacheMap.keys.forEach((key2) => {
			this._cacheMap.delete(key2);
		});
	}
	/**
	* All loader parsers registered
	* @advanced
	*/
	get parsers() {
		return this._parsers;
	}
};
var Cache = new CacheClass();
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/shared/texture/utils/textureFrom.mjs
var sources = [];
extensions.handleByList(ExtensionType.TextureSource, sources);
function textureSourceFrom(options = {}) {
	const hasResource = options && options.resource;
	const res = hasResource ? options.resource : options;
	const opts = hasResource ? options : { resource: options };
	for (let i = 0; i < sources.length; i++) {
		const Source = sources[i];
		if (Source.test(res)) return new Source(opts);
	}
	throw new Error(`Could not find a source type for resource: ${opts.resource}`);
}
function resourceToTexture(options = {}, skipCache = false) {
	const hasResource = options && options.resource;
	const resource = hasResource ? options.resource : options;
	const opts = hasResource ? options : { resource: options };
	if (!skipCache && Cache.has(resource)) return Cache.get(resource);
	const texture = new Texture({ source: textureSourceFrom(opts) });
	texture.on("destroy", () => {
		if (Cache.has(resource)) Cache.remove(resource);
	});
	if (!skipCache) Cache.set(resource, texture);
	return texture;
}
function textureFrom(id, skipCache = false) {
	if (typeof id === "string") return Cache.get(id);
	else if (id instanceof TextureSource) return new Texture({ source: id });
	return resourceToTexture(id, skipCache);
}
Texture.from = textureFrom;
TextureSource.from = textureSourceFrom;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/init.mjs
extensions.add(AlphaMask, ColorMask, StencilMask, VideoSource, ImageSource, CanvasSource, BufferImageSource);
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/assets/loader/parsers/LoaderParser.mjs
var LoaderParserPriority = /* @__PURE__ */ ((LoaderParserPriority2) => {
	LoaderParserPriority2[LoaderParserPriority2["Low"] = 0] = "Low";
	LoaderParserPriority2[LoaderParserPriority2["Normal"] = 1] = "Normal";
	LoaderParserPriority2[LoaderParserPriority2["High"] = 2] = "High";
	return LoaderParserPriority2;
})(LoaderParserPriority || {});
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/utils/path.mjs
function assertPath(path2) {
	if (typeof path2 !== "string") throw new TypeError(`Path must be a string. Received ${JSON.stringify(path2)}`);
}
function removeUrlParams(url) {
	return url.split("?")[0].split("#")[0];
}
function escapeRegExp(string) {
	return string.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}
function replaceAll(str, find, replace) {
	return str.replace(new RegExp(escapeRegExp(find), "g"), replace);
}
function normalizeStringPosix(path2, allowAboveRoot) {
	let res = "";
	let lastSegmentLength = 0;
	let lastSlash = -1;
	let dots = 0;
	let code = -1;
	for (let i = 0; i <= path2.length; ++i) {
		if (i < path2.length) code = path2.charCodeAt(i);
		else if (code === 47) break;
		else code = 47;
		if (code === 47) {
			if (lastSlash === i - 1 || dots === 1) {} else if (lastSlash !== i - 1 && dots === 2) {
				if (res.length < 2 || lastSegmentLength !== 2 || res.charCodeAt(res.length - 1) !== 46 || res.charCodeAt(res.length - 2) !== 46) {
					if (res.length > 2) {
						const lastSlashIndex = res.lastIndexOf("/");
						if (lastSlashIndex !== res.length - 1) {
							if (lastSlashIndex === -1) {
								res = "";
								lastSegmentLength = 0;
							} else {
								res = res.slice(0, lastSlashIndex);
								lastSegmentLength = res.length - 1 - res.lastIndexOf("/");
							}
							lastSlash = i;
							dots = 0;
							continue;
						}
					} else if (res.length === 2 || res.length === 1) {
						res = "";
						lastSegmentLength = 0;
						lastSlash = i;
						dots = 0;
						continue;
					}
				}
				if (allowAboveRoot) {
					if (res.length > 0) res += "/..";
					else res = "..";
					lastSegmentLength = 2;
				}
			} else {
				if (res.length > 0) res += `/${path2.slice(lastSlash + 1, i)}`;
				else res = path2.slice(lastSlash + 1, i);
				lastSegmentLength = i - lastSlash - 1;
			}
			lastSlash = i;
			dots = 0;
		} else if (code === 46 && dots !== -1) ++dots;
		else dots = -1;
	}
	return res;
}
var path = {
	/**
	* Converts a path to posix format.
	* @param path - The path to convert to posix
	* @example
	* ```ts
	* // Convert a Windows path to POSIX format
	* path.toPosix('C:\\Users\\User\\Documents\\file.txt');
	* // -> 'C:/Users/User/Documents/file.txt'
	* ```
	*/
	toPosix(path2) {
		return replaceAll(path2, "\\", "/");
	},
	/**
	* Checks if the path is a URL e.g. http://, https://
	* @param path - The path to check
	* @example
	* ```ts
	* // Check if a path is a URL
	* path.isUrl('http://www.example.com');
	* // -> true
	* path.isUrl('C:/Users/User/Documents/file.txt');
	* // -> false
	* ```
	*/
	isUrl(path2) {
		return /^https?:/.test(this.toPosix(path2));
	},
	/**
	* Checks if the path is a data URL
	* @param path - The path to check
	* @example
	* ```ts
	* // Check if a path is a data URL
	* path.isDataUrl('data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAUA...');
	* // -> true
	* ```
	*/
	isDataUrl(path2) {
		return /^data:([a-z]+\/[a-z0-9-+.]+(;[a-z0-9-.!#$%*+.{}|~`]+=[a-z0-9-.!#$%*+.{}()_|~`]+)*)?(;base64)?,([a-z0-9!$&',()*+;=\-._~:@\/?%\s<>]*?)$/i.test(path2);
	},
	/**
	* Checks if the path is a blob URL
	* @param path - The path to check
	* @example
	* ```ts
	* // Check if a path is a blob URL
	* path.isBlobUrl('blob:http://www.example.com/12345678-1234-1234-1234-123456789012');
	* // -> true
	* ```
	*/
	isBlobUrl(path2) {
		return path2.startsWith("blob:");
	},
	/**
	* Checks if the path has a protocol e.g. http://, https://, file:///, data:, blob:, C:/
	* This will return true for windows file paths
	* @param path - The path to check
	* @example
	* ```ts
	* // Check if a path has a protocol
	* path.hasProtocol('http://www.example.com');
	* // -> true
	* path.hasProtocol('C:/Users/User/Documents/file.txt');
	* // -> true
	* ```
	*/
	hasProtocol(path2) {
		return /^[^/:]+:/.test(this.toPosix(path2));
	},
	/**
	* Returns the protocol of the path e.g. http://, https://, file:///, data:, blob:, C:/
	* @param path - The path to get the protocol from
	* @example
	* ```ts
	* // Get the protocol from a URL
	* path.getProtocol('http://www.example.com/path/to/resource');
	* // -> 'http://'
	* // Get the protocol from a file path
	* path.getProtocol('C:/Users/User/Documents/file.txt');
	* // -> 'C:/'
	* ```
	*/
	getProtocol(path2) {
		assertPath(path2);
		path2 = this.toPosix(path2);
		const matchFile = /^file:\/\/\//.exec(path2);
		if (matchFile) return matchFile[0];
		const matchProtocol = /^[^/:]+:\/{0,2}/.exec(path2);
		if (matchProtocol) return matchProtocol[0];
		return "";
	},
	/**
	* Converts URL to an absolute path.
	* When loading from a Web Worker, we must use absolute paths.
	* If the URL is already absolute we return it as is
	* If it's not, we convert it
	* @param url - The URL to test
	* @param customBaseUrl - The base URL to use
	* @param customRootUrl - The root URL to use
	* @example
	* ```ts
	* // Convert a relative URL to an absolute path
	* path.toAbsolute('images/texture.png', 'http://example.com/assets/');
	* // -> 'http://example.com/assets/images/texture.png'
	* ```
	*/
	toAbsolute(url, customBaseUrl, customRootUrl) {
		assertPath(url);
		if (this.isDataUrl(url) || this.isBlobUrl(url)) return url;
		const baseUrl = removeUrlParams(this.toPosix(customBaseUrl ?? DOMAdapter.get().getBaseUrl()));
		const rootUrl = removeUrlParams(this.toPosix(customRootUrl ?? this.rootname(baseUrl)));
		url = this.toPosix(url);
		if (url.startsWith("/")) return path.join(rootUrl, url.slice(1));
		return this.isAbsolute(url) ? url : this.join(baseUrl, url);
	},
	/**
	* Normalizes the given path, resolving '..' and '.' segments
	* @param path - The path to normalize
	* @example
	* ```ts
	* // Normalize a path with relative segments
	* path.normalize('http://www.example.com/foo/bar/../baz');
	* // -> 'http://www.example.com/foo/baz'
	* // Normalize a file path with relative segments
	* path.normalize('C:\\Users\\User\\Documents\\..\\file.txt');
	* // -> 'C:/Users/User/file.txt'
	* ```
	*/
	normalize(path2) {
		assertPath(path2);
		if (path2.length === 0) return ".";
		if (this.isDataUrl(path2) || this.isBlobUrl(path2)) return path2;
		path2 = this.toPosix(path2);
		let protocol = "";
		const isAbsolute = path2.startsWith("/");
		if (this.hasProtocol(path2)) {
			protocol = this.rootname(path2);
			path2 = path2.slice(protocol.length);
		}
		const trailingSeparator = path2.endsWith("/");
		path2 = normalizeStringPosix(path2, false);
		if (path2.length > 0 && trailingSeparator) path2 += "/";
		if (isAbsolute) return `/${path2}`;
		return protocol + path2;
	},
	/**
	* Determines if path is an absolute path.
	* Absolute paths can be urls, data urls, or paths on disk
	* @param path - The path to test
	* @example
	* ```ts
	* // Check if a path is absolute
	* path.isAbsolute('http://www.example.com/foo/bar');
	* // -> true
	* path.isAbsolute('C:/Users/User/Documents/file.txt');
	* // -> true
	* ```
	*/
	isAbsolute(path2) {
		assertPath(path2);
		path2 = this.toPosix(path2);
		if (this.hasProtocol(path2)) return true;
		return path2.startsWith("/");
	},
	/**
	* Joins all given path segments together using the platform-specific separator as a delimiter,
	* then normalizes the resulting path
	* @param segments - The segments of the path to join
	* @example
	* ```ts
	* // Join multiple path segments
	* path.join('assets', 'images', 'sprite.png');
	* // -> 'assets/images/sprite.png'
	* // Join with relative segments
	* path.join('assets', 'images', '../textures', 'sprite.png');
	* // -> 'assets/textures/sprite.png'
	* ```
	*/
	join(...segments) {
		if (segments.length === 0) return ".";
		let joined;
		for (let i = 0; i < segments.length; ++i) {
			const arg = segments[i];
			assertPath(arg);
			if (arg.length > 0) {
				if (joined === void 0) joined = arg;
				else {
					const prevArg = segments[i - 1] ?? "";
					if (this.joinExtensions.includes(this.extname(prevArg).toLowerCase())) joined += `/../${arg}`;
					else joined += `/${arg}`;
				}
			}
		}
		if (joined === void 0) return ".";
		return this.normalize(joined);
	},
	/**
	* Returns the directory name of a path
	* @param path - The path to parse
	* @example
	* ```ts
	* // Get the directory name of a path
	* path.dirname('http://www.example.com/foo/bar/baz.png');
	* // -> 'http://www.example.com/foo/bar'
	* // Get the directory name of a file path
	* path.dirname('C:/Users/User/Documents/file.txt');
	* // -> 'C:/Users/User/Documents'
	* ```
	*/
	dirname(path2) {
		assertPath(path2);
		if (path2.length === 0) return ".";
		path2 = this.toPosix(path2);
		let code = path2.charCodeAt(0);
		const hasRoot = code === 47;
		let end = -1;
		let matchedSlash = true;
		const proto = this.getProtocol(path2);
		const origpath = path2;
		path2 = path2.slice(proto.length);
		for (let i = path2.length - 1; i >= 1; --i) {
			code = path2.charCodeAt(i);
			if (code === 47) {
				if (!matchedSlash) {
					end = i;
					break;
				}
			} else matchedSlash = false;
		}
		if (end === -1) return hasRoot ? "/" : this.isUrl(origpath) ? proto + path2 : proto;
		if (hasRoot && end === 1) return "//";
		return proto + path2.slice(0, end);
	},
	/**
	* Returns the root of the path e.g. /, C:/, file:///, http://domain.com/
	* @param path - The path to parse
	* @example
	* ```ts
	* // Get the root of a URL
	* path.rootname('http://www.example.com/foo/bar/baz.png');
	* // -> 'http://www.example.com/'
	* // Get the root of a file path
	* path.rootname('C:/Users/User/Documents/file.txt');
	* // -> 'C:/'
	* ```
	*/
	rootname(path2) {
		assertPath(path2);
		path2 = this.toPosix(path2);
		let root = "";
		if (path2.startsWith("/")) root = "/";
		else root = this.getProtocol(path2);
		if (this.isUrl(path2)) {
			const index = path2.indexOf("/", root.length);
			if (index !== -1) root = path2.slice(0, index);
			else root = path2;
			if (!root.endsWith("/")) root += "/";
		}
		return root;
	},
	/**
	* Returns the last portion of a path
	* @param path - The path to test
	* @param ext - Optional extension to remove
	* @example
	* ```ts
	* // Get the basename of a URL
	* path.basename('http://www.example.com/foo/bar/baz.png');
	* // -> 'baz.png'
	* // Get the basename of a file path
	* path.basename('C:/Users/User/Documents/file.txt');
	* // -> 'file.txt'
	* ```
	*/
	basename(path2, ext) {
		assertPath(path2);
		if (ext) assertPath(ext);
		path2 = removeUrlParams(this.toPosix(path2));
		let start = 0;
		let end = -1;
		let matchedSlash = true;
		let i;
		if (ext !== void 0 && ext.length > 0 && ext.length <= path2.length) {
			if (ext.length === path2.length && ext === path2) return "";
			let extIdx = ext.length - 1;
			let firstNonSlashEnd = -1;
			for (i = path2.length - 1; i >= 0; --i) {
				const code = path2.charCodeAt(i);
				if (code === 47) {
					if (!matchedSlash) {
						start = i + 1;
						break;
					}
				} else {
					if (firstNonSlashEnd === -1) {
						matchedSlash = false;
						firstNonSlashEnd = i + 1;
					}
					if (extIdx >= 0) {
						if (code === ext.charCodeAt(extIdx)) {
							if (--extIdx === -1) end = i;
						} else {
							extIdx = -1;
							end = firstNonSlashEnd;
						}
					}
				}
			}
			if (start === end) end = firstNonSlashEnd;
			else if (end === -1) end = path2.length;
			return path2.slice(start, end);
		}
		for (i = path2.length - 1; i >= 0; --i) if (path2.charCodeAt(i) === 47) {
			if (!matchedSlash) {
				start = i + 1;
				break;
			}
		} else if (end === -1) {
			matchedSlash = false;
			end = i + 1;
		}
		if (end === -1) return "";
		return path2.slice(start, end);
	},
	/**
	* Returns the extension of the path, from the last occurrence of the . (period) character to end of string in the last
	* portion of the path. If there is no . in the last portion of the path, or if there are no . characters other than
	* the first character of the basename of path, an empty string is returned.
	* @param path - The path to parse
	* @example
	* ```ts
	* // Get the extension of a URL
	* path.extname('http://www.example.com/foo/bar/baz.png');
	* // -> '.png'
	* // Get the extension of a file path
	* path.extname('C:/Users/User/Documents/file.txt');
	* // -> '.txt'
	* ```
	*/
	extname(path2) {
		assertPath(path2);
		path2 = removeUrlParams(this.toPosix(path2));
		let startDot = -1;
		let startPart = 0;
		let end = -1;
		let matchedSlash = true;
		let preDotState = 0;
		for (let i = path2.length - 1; i >= 0; --i) {
			const code = path2.charCodeAt(i);
			if (code === 47) {
				if (!matchedSlash) {
					startPart = i + 1;
					break;
				}
				continue;
			}
			if (end === -1) {
				matchedSlash = false;
				end = i + 1;
			}
			if (code === 46) {
				if (startDot === -1) startDot = i;
				else if (preDotState !== 1) preDotState = 1;
			} else if (startDot !== -1) preDotState = -1;
		}
		if (startDot === -1 || end === -1 || preDotState === 0 || preDotState === 1 && startDot === end - 1 && startDot === startPart + 1) return "";
		return path2.slice(startDot, end);
	},
	/**
	* Parses a path into an object containing the 'root', `dir`, `base`, `ext`, and `name` properties.
	* @param path - The path to parse
	* @example
	* ```ts
	* // Parse a URL
	* const parsed = path.parse('http://www.example.com/foo/bar/baz.png');
	* // -> {
	* //   root: 'http://www.example.com/',
	* //   dir: 'http://www.example.com/foo/bar',
	* //   base: 'baz.png',
	* //   ext: '.png',
	* //   name: 'baz'
	* // }
	* // Parse a file path
	* const parsedFile = path.parse('C:/Users/User/Documents/file.txt');
	* // -> {
	* //   root: 'C:/',
	* //   dir: 'C:/Users/User/Documents',
	* //   base: 'file.txt',
	* //   ext: '.txt',
	* //   name: 'file'
	* // }
	* ```
	*/
	parse(path2) {
		assertPath(path2);
		const ret = {
			root: "",
			dir: "",
			base: "",
			ext: "",
			name: ""
		};
		if (path2.length === 0) return ret;
		path2 = removeUrlParams(this.toPosix(path2));
		let code = path2.charCodeAt(0);
		const isAbsolute = this.isAbsolute(path2);
		let start;
		ret.root = this.rootname(path2);
		if (isAbsolute || this.hasProtocol(path2)) start = 1;
		else start = 0;
		let startDot = -1;
		let startPart = 0;
		let end = -1;
		let matchedSlash = true;
		let i = path2.length - 1;
		let preDotState = 0;
		for (; i >= start; --i) {
			code = path2.charCodeAt(i);
			if (code === 47) {
				if (!matchedSlash) {
					startPart = i + 1;
					break;
				}
				continue;
			}
			if (end === -1) {
				matchedSlash = false;
				end = i + 1;
			}
			if (code === 46) {
				if (startDot === -1) startDot = i;
				else if (preDotState !== 1) preDotState = 1;
			} else if (startDot !== -1) preDotState = -1;
		}
		if (startDot === -1 || end === -1 || preDotState === 0 || preDotState === 1 && startDot === end - 1 && startDot === startPart + 1) {
			if (end !== -1) {
				if (startPart === 0 && isAbsolute) ret.base = ret.name = path2.slice(1, end);
				else ret.base = ret.name = path2.slice(startPart, end);
			}
		} else {
			if (startPart === 0 && isAbsolute) {
				ret.name = path2.slice(1, startDot);
				ret.base = path2.slice(1, end);
			} else {
				ret.name = path2.slice(startPart, startDot);
				ret.base = path2.slice(startPart, end);
			}
			ret.ext = path2.slice(startDot, end);
		}
		ret.dir = this.dirname(path2);
		return ret;
	},
	sep: "/",
	delimiter: ":",
	joinExtensions: [".html"]
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/assets/utils/createStringVariations.mjs
function processX(base, ids, depth, result, tags) {
	const id = ids[depth];
	for (let i = 0; i < id.length; i++) {
		const value = id[i];
		if (depth < ids.length - 1) processX(base.replace(result[depth], value), ids, depth + 1, result, tags);
		else tags.push(base.replace(result[depth], value));
	}
}
function createStringVariations(string) {
	const result = string.match(/\{(.*?)\}/g);
	const tags = [];
	if (result) {
		const ids = [];
		result.forEach((vars) => {
			const split = vars.substring(1, vars.length - 1).split(",");
			ids.push(split);
		});
		processX(string, ids, 0, result, tags);
	} else tags.push(string);
	return tags;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/assets/utils/isSingleItem.mjs
var isSingleItem = (item) => !Array.isArray(item);
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/assets/resolver/Resolver.mjs
var Resolver = class {
	constructor() {
		this._defaultBundleIdentifierOptions = {
			connector: "-",
			createBundleAssetId: (bundleId, assetId) => `${bundleId}${this._bundleIdConnector}${assetId}`,
			extractAssetIdFromBundle: (bundleId, assetBundleId) => assetBundleId.replace(`${bundleId}${this._bundleIdConnector}`, "")
		};
		/** The character that is used to connect the bundleId and the assetId when generating a bundle asset id key */
		this._bundleIdConnector = this._defaultBundleIdentifierOptions.connector;
		/**
		* A function that generates a bundle asset id key from a bundleId and an assetId
		* @param bundleId - the bundleId
		* @param assetId  - the assetId
		* @returns the bundle asset id key
		*/
		this._createBundleAssetId = this._defaultBundleIdentifierOptions.createBundleAssetId;
		/**
		* A function that generates an assetId from a bundle asset id key. This is the reverse of generateBundleAssetId
		* @param bundleId - the bundleId
		* @param assetBundleId - the bundle asset id key
		* @returns the assetId
		*/
		this._extractAssetIdFromBundle = this._defaultBundleIdentifierOptions.extractAssetIdFromBundle;
		this._assetMap = {};
		this._preferredOrder = [];
		this._parsers = [];
		this._resolverHash = {};
		this._bundles = {};
	}
	/**
	* Override how the resolver deals with generating bundle ids.
	* must be called before any bundles are added
	* @param bundleIdentifier - the bundle identifier options
	*/
	setBundleIdentifier(bundleIdentifier) {
		this._bundleIdConnector = bundleIdentifier.connector ?? this._bundleIdConnector;
		this._createBundleAssetId = bundleIdentifier.createBundleAssetId ?? this._createBundleAssetId;
		this._extractAssetIdFromBundle = bundleIdentifier.extractAssetIdFromBundle ?? this._extractAssetIdFromBundle;
		if (this._extractAssetIdFromBundle("foo", this._createBundleAssetId("foo", "bar")) !== "bar") throw new Error("[Resolver] GenerateBundleAssetId are not working correctly");
	}
	/**
	* Let the resolver know which assets you prefer to use when resolving assets.
	* Multiple prefer user defined rules can be added.
	* @example
	* resolver.prefer({
	*     // first look for something with the correct format, and then then correct resolution
	*     priority: ['format', 'resolution'],
	*     params:{
	*         format:'webp', // prefer webp images
	*         resolution: 2, // prefer a resolution of 2
	*     }
	* })
	* resolver.add('foo', ['bar@2x.webp', 'bar@2x.png', 'bar.webp', 'bar.png']);
	* resolver.resolveUrl('foo') // => 'bar@2x.webp'
	* @param preferOrders - the prefer options
	*/
	prefer(...preferOrders) {
		preferOrders.forEach((prefer) => {
			this._preferredOrder.push(prefer);
			if (!prefer.priority) prefer.priority = Object.keys(prefer.params);
		});
		this._resolverHash = {};
	}
	/**
	* Set the base path to prepend to all urls when resolving
	* @example
	* resolver.basePath = 'https://home.com/';
	* resolver.add('foo', 'bar.ong');
	* resolver.resolveUrl('foo', 'bar.png'); // => 'https://home.com/bar.png'
	* @param basePath - the base path to use
	*/
	set basePath(basePath) {
		this._basePath = basePath;
	}
	get basePath() {
		return this._basePath;
	}
	/**
	* Set the root path for root-relative URLs. By default the `basePath`'s root is used. If no `basePath` is set, then the
	* default value for browsers is `window.location.origin`
	* @example
	* // Application hosted on https://home.com/some-path/index.html
	* resolver.basePath = 'https://home.com/some-path/';
	* resolver.rootPath = 'https://home.com/';
	* resolver.add('foo', '/bar.png');
	* resolver.resolveUrl('foo', '/bar.png'); // => 'https://home.com/bar.png'
	* @param rootPath - the root path to use
	*/
	set rootPath(rootPath) {
		this._rootPath = rootPath;
	}
	get rootPath() {
		return this._rootPath;
	}
	/**
	* All the active URL parsers that help the parser to extract information and create
	* an asset object-based on parsing the URL itself.
	*
	* Can be added using the extensions API
	* @example
	* resolver.add('foo', [
	*     {
	*         resolution: 2,
	*         format: 'png',
	*         src: 'image@2x.png',
	*     },
	*     {
	*         resolution:1,
	*         format:'png',
	*         src: 'image.png',
	*     },
	* ]);
	*
	* // With a url parser the information such as resolution and file format could extracted from the url itself:
	* extensions.add({
	*     extension: ExtensionType.ResolveParser,
	*     test: loadTextures.test, // test if url ends in an image
	*     parse: (value: string) =>
	*     ({
	*         resolution: parseFloat(Resolver.RETINA_PREFIX.exec(value)?.[1] ?? '1'),
	*         format: value.split('.').pop(),
	*         src: value,
	*     }),
	* });
	*
	* // Now resolution and format can be extracted from the url
	* resolver.add('foo', [
	*     'image@2x.png',
	*     'image.png',
	* ]);
	*/
	get parsers() {
		return this._parsers;
	}
	/** Used for testing, this resets the resolver to its initial state */
	reset() {
		this.setBundleIdentifier(this._defaultBundleIdentifierOptions);
		this._assetMap = {};
		this._preferredOrder = [];
		this._resolverHash = {};
		this._rootPath = null;
		this._basePath = null;
		this._manifest = null;
		this._bundles = {};
		this._defaultSearchParams = null;
	}
	/**
	* Sets the default URL search parameters for the URL resolver. The urls can be specified as a string or an object.
	* @param searchParams - the default url parameters to append when resolving urls
	*/
	setDefaultSearchParams(searchParams) {
		if (typeof searchParams === "string") this._defaultSearchParams = searchParams;
		else {
			const queryValues = searchParams;
			this._defaultSearchParams = Object.keys(queryValues).map((key) => `${encodeURIComponent(key)}=${encodeURIComponent(queryValues[key])}`).join("&");
		}
	}
	/**
	* Returns the aliases for a given asset
	* @param asset - the asset to get the aliases for
	*/
	getAlias(asset) {
		const { alias, src } = asset;
		return convertToList(alias || src, (value) => {
			if (typeof value === "string") return value;
			if (Array.isArray(value)) return value.map((v) => v?.src ?? v);
			if (value?.src) return value.src;
			return value;
		}, true);
	}
	/**
	* Removes the specified alias for an asset.
	*
	* This only removes the alias mapping. It does **not** remove, unload, or destroy the
	* underlying asset. If the asset is already cached, it stays in memory until you call
	* `Assets.unload`.
	*
	* If `asset` is provided, the alias is only removed when the resolver's current mapping for
	* that alias matches the given `ResolvedAsset`. This lets you avoid accidentally removing an
	* alias that has been reassigned.
	*
	* Silently returns if the alias does not exist or the asset does not match.
	* @param alias - the alias to remove
	* @param asset - only remove the alias if it is currently assigned to this asset
	* @example
	* ```ts
	* resolver.add({ alias: 'hero', src: 'hero.png' });
	*
	* // Simple removal
	* resolver.removeAlias('hero');
	*
	* // Conditional removal — only if alias currently maps to a specific asset
	* const resolved = resolver.resolve('hero');
	* resolver.removeAlias('hero', resolved);
	* ```
	*/
	removeAlias(alias, asset) {
		if (!this._assetMap[alias]) return;
		if (asset && asset !== this._resolverHash[alias]) return;
		delete this._resolverHash[alias];
		delete this._assetMap[alias];
	}
	/**
	* Add a manifest to the asset resolver. This is a nice way to add all the asset information in one go.
	* generally a manifest would be built using a tool.
	* @param manifest - the manifest to add to the resolver
	*/
	addManifest(manifest) {
		if (this._manifest) warn("[Resolver] Manifest already exists, this will be overwritten");
		this._manifest = manifest;
		manifest.bundles.forEach((bundle) => {
			this.addBundle(bundle.name, bundle.assets);
		});
	}
	/**
	* This adds a bundle of assets in one go so that you can resolve them as a group.
	* For example you could add a bundle for each screen in you pixi app
	* @example
	* resolver.addBundle('animals', [
	*  { alias: 'bunny', src: 'bunny.png' },
	*  { alias: 'chicken', src: 'chicken.png' },
	*  { alias: 'thumper', src: 'thumper.png' },
	* ]);
	* // or
	* resolver.addBundle('animals', {
	*     bunny: 'bunny.png',
	*     chicken: 'chicken.png',
	*     thumper: 'thumper.png',
	* });
	*
	* const resolvedAssets = await resolver.resolveBundle('animals');
	* @param bundleId - The id of the bundle to add
	* @param assets - A record of the asset or assets that will be chosen from when loading via the specified key
	*/
	addBundle(bundleId, assets) {
		const assetNames = [];
		let convertedAssets = assets;
		if (!Array.isArray(assets)) convertedAssets = Object.entries(assets).map(([alias, src]) => {
			if (typeof src === "string" || Array.isArray(src)) return {
				alias,
				src
			};
			return {
				alias,
				...src
			};
		});
		convertedAssets.forEach((asset) => {
			const srcs = asset.src;
			const aliases = asset.alias;
			let ids;
			if (typeof aliases === "string") {
				const bundleAssetId = this._createBundleAssetId(bundleId, aliases);
				assetNames.push(bundleAssetId);
				ids = [aliases, bundleAssetId];
			} else {
				const bundleIds = aliases.map((name) => this._createBundleAssetId(bundleId, name));
				assetNames.push(...bundleIds);
				ids = [...aliases, ...bundleIds];
			}
			this.add({
				...asset,
				alias: ids,
				src: srcs
			});
		});
		this._bundles[bundleId] = assetNames;
	}
	/**
	* Tells the resolver what keys are associated with witch asset.
	* The most important thing the resolver does
	* @example
	* // Single key, single asset:
	* resolver.add({alias: 'foo', src: 'bar.png');
	* resolver.resolveUrl('foo') // => 'bar.png'
	*
	* // Multiple keys, single asset:
	* resolver.add({alias: ['foo', 'boo'], src: 'bar.png'});
	* resolver.resolveUrl('foo') // => 'bar.png'
	* resolver.resolveUrl('boo') // => 'bar.png'
	*
	* // Multiple keys, multiple assets:
	* resolver.add({alias: ['foo', 'boo'], src: ['bar.png', 'bar.webp']});
	* resolver.resolveUrl('foo') // => 'bar.png'
	*
	* // Add custom data attached to the resolver
	* Resolver.add({
	*     alias: 'bunnyBooBooSmooth',
	*     src: 'bunny{png,webp}',
	*     data: { scaleMode:SCALE_MODES.NEAREST }, // Base texture options
	* });
	*
	* resolver.resolve('bunnyBooBooSmooth') // => { src: 'bunny.png', data: { scaleMode: SCALE_MODES.NEAREST } }
	* @param aliases - the UnresolvedAsset or array of UnresolvedAssets to add to the resolver
	*/
	add(aliases) {
		const assets = [];
		if (Array.isArray(aliases)) assets.push(...aliases);
		else assets.push(aliases);
		let keyCheck = (key) => {
			if (this.hasKey(key)) warn(`[Resolver] already has key: ${key} overwriting`);
		};
		convertToList(assets).forEach((asset) => {
			const { src } = asset;
			let { data, format, loadParser: userDefinedLoadParser, parser: userDefinedParser } = asset;
			const srcsToUse = convertToList(src).map((src2) => {
				if (typeof src2 === "string") return createStringVariations(src2);
				return Array.isArray(src2) ? src2 : [src2];
			});
			const aliasesToUse = this.getAlias(asset);
			Array.isArray(aliasesToUse) ? aliasesToUse.forEach(keyCheck) : keyCheck(aliasesToUse);
			const resolvedAssets = [];
			const parseUrl = (url) => {
				return {
					src: url,
					...this._parsers.find((p) => p.test(url))?.parse(url)
				};
			};
			srcsToUse.forEach((srcs) => {
				srcs.forEach((src2) => {
					let formattedAsset = {};
					if (typeof src2 !== "object") formattedAsset = parseUrl(src2);
					else {
						data = src2.data ?? data;
						format = src2.format ?? format;
						if (src2.loadParser || src2.parser) {
							userDefinedLoadParser = src2.loadParser ?? userDefinedLoadParser;
							userDefinedParser = src2.parser ?? userDefinedParser;
						}
						formattedAsset = {
							...parseUrl(src2.src),
							...src2
						};
					}
					if (!aliasesToUse) throw new Error(`[Resolver] alias is undefined for this asset: ${formattedAsset.src}`);
					formattedAsset = this._buildResolvedAsset(formattedAsset, {
						aliases: aliasesToUse,
						data,
						format,
						loadParser: userDefinedLoadParser,
						parser: userDefinedParser,
						progressSize: asset.progressSize
					});
					resolvedAssets.push(formattedAsset);
				});
			});
			aliasesToUse.forEach((alias) => {
				this._assetMap[alias] = resolvedAssets;
			});
		});
	}
	/**
	* If the resolver has had a manifest set via setManifest, this will return the assets urls for
	* a given bundleId or bundleIds.
	* @example
	* // Manifest Example
	* const manifest = {
	*     bundles: [
	*         {
	*             name: 'load-screen',
	*             assets: [
	*                 {
	*                     alias: 'background',
	*                     src: 'sunset.png',
	*                 },
	*                 {
	*                     alias: 'bar',
	*                     src: 'load-bar.{png,webp}',
	*                 },
	*             ],
	*         },
	*         {
	*             name: 'game-screen',
	*             assets: [
	*                 {
	*                     alias: 'character',
	*                     src: 'robot.png',
	*                 },
	*                 {
	*                     alias: 'enemy',
	*                     src: 'bad-guy.png',
	*                 },
	*             ],
	*         },
	*     ]
	* };
	*
	* resolver.setManifest(manifest);
	* const resolved = resolver.resolveBundle('load-screen');
	* @param bundleIds - The bundle ids to resolve
	* @returns All the bundles assets or a hash of assets for each bundle specified
	*/
	resolveBundle(bundleIds) {
		const singleAsset = isSingleItem(bundleIds);
		bundleIds = convertToList(bundleIds);
		const out = {};
		bundleIds.forEach((bundleId) => {
			const assetNames = this._bundles[bundleId];
			if (assetNames) {
				const results = this.resolve(assetNames);
				const assets = {};
				for (const key in results) {
					const asset = results[key];
					assets[this._extractAssetIdFromBundle(bundleId, key)] = asset;
				}
				out[bundleId] = assets;
			}
		});
		return singleAsset ? out[bundleIds[0]] : out;
	}
	/**
	* Does exactly what resolve does, but returns just the URL rather than the whole asset object
	* @param key - The key or keys to resolve
	* @returns - The URLs associated with the key(s)
	*/
	resolveUrl(key) {
		const result = this.resolve(key);
		if (typeof key !== "string") {
			const out = {};
			for (const i in result) out[i] = result[i].src;
			return out;
		}
		return result.src;
	}
	resolve(keys) {
		const singleAsset = isSingleItem(keys);
		keys = convertToList(keys);
		const result = {};
		keys.forEach((key) => {
			if (!this._resolverHash[key]) {
				if (this._assetMap[key]) {
					let assets = this._assetMap[key];
					const preferredOrder = this._getPreferredOrder(assets);
					preferredOrder?.priority.forEach((priorityKey) => {
						preferredOrder.params[priorityKey].forEach((value) => {
							const filteredAssets = assets.filter((asset) => {
								if (asset[priorityKey]) return asset[priorityKey] === value;
								return false;
							});
							if (filteredAssets.length) assets = filteredAssets;
						});
					});
					this._resolverHash[key] = assets[0];
				} else this._resolverHash[key] = this._buildResolvedAsset({
					alias: [key],
					src: key
				}, {});
			}
			result[key] = this._resolverHash[key];
		});
		return singleAsset ? result[keys[0]] : result;
	}
	/**
	* Checks if an asset with a given key exists in the resolver
	* @param key - The key of the asset
	*/
	hasKey(key) {
		return !!this._assetMap[key];
	}
	/**
	* Checks if a bundle with the given key exists in the resolver
	* @param key - The key of the bundle
	*/
	hasBundle(key) {
		return !!this._bundles[key];
	}
	/**
	* Internal function for figuring out what prefer criteria an asset should use.
	* @param assets
	*/
	_getPreferredOrder(assets) {
		for (let i = 0; i < assets.length; i++) {
			const asset = assets[i];
			const preferred = this._preferredOrder.find((preference) => preference.params.format.includes(asset.format));
			if (preferred) return preferred;
		}
		return this._preferredOrder[0];
	}
	/**
	* Appends the default url parameters to the url
	* @param url - The url to append the default parameters to
	* @returns - The url with the default parameters appended
	*/
	_appendDefaultSearchParams(url) {
		if (!this._defaultSearchParams) return url;
		return `${url}${/\?/.test(url) ? "&" : "?"}${this._defaultSearchParams}`;
	}
	_buildResolvedAsset(formattedAsset, data) {
		const { aliases, data: assetData, loadParser, parser, format, progressSize } = data;
		if (this._basePath || this._rootPath) formattedAsset.src = path.toAbsolute(formattedAsset.src, this._basePath, this._rootPath);
		formattedAsset.alias = aliases ?? formattedAsset.alias ?? [formattedAsset.src];
		formattedAsset.src = this._appendDefaultSearchParams(formattedAsset.src);
		formattedAsset.data = {
			...assetData || {},
			...formattedAsset.data
		};
		formattedAsset.loadParser = loadParser ?? formattedAsset.loadParser;
		formattedAsset.parser = parser ?? formattedAsset.parser;
		formattedAsset.format = format ?? formattedAsset.format ?? getUrlExtension(formattedAsset.src);
		if (progressSize !== void 0) formattedAsset.progressSize = progressSize;
		return formattedAsset;
	}
};
/**
* The prefix that denotes a URL is for a retina asset.
* @default /@([0-9\.]+)x/
* @example `@2x`
*/
Resolver.RETINA_PREFIX = /@([0-9\.]+)x/;
function getUrlExtension(url) {
	return url.split(".").pop().split("?").shift().split("#").shift();
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/assets/utils/copySearchParams.mjs
var copySearchParams = (targetUrl, sourceUrl) => {
	const searchParams = sourceUrl.split("?")[1];
	if (searchParams) targetUrl += `?${searchParams}`;
	return targetUrl;
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/spritesheet/Spritesheet.mjs
var _Spritesheet = class _Spritesheet {
	constructor(optionsOrTexture, arg1) {
		/** For multi-packed spritesheets, this contains a reference to all the other spritesheets it depends on. */
		this.linkedSheets = [];
		let options = optionsOrTexture;
		if (optionsOrTexture?.source instanceof TextureSource) options = {
			texture: optionsOrTexture,
			data: arg1
		};
		const { texture, data, cachePrefix = "" } = options;
		this.cachePrefix = cachePrefix;
		this._texture = texture instanceof Texture ? texture : null;
		this.textureSource = texture.source;
		this.textures = {};
		this.animations = {};
		this.data = data;
		const metaResolution = parseFloat(data.meta.scale);
		if (metaResolution) {
			this.resolution = metaResolution;
			texture.source.resolution = this.resolution;
		} else this.resolution = texture.source._resolution;
		this._frames = this.data.frames;
		this._frameKeys = Object.keys(this._frames);
		this._batchIndex = 0;
		this._callback = null;
	}
	/**
	* Parse spritesheet from loaded data. This is done asynchronously
	* to prevent creating too many Texture within a single process.
	*/
	parse() {
		return new Promise((resolve) => {
			this._callback = resolve;
			this._batchIndex = 0;
			if (this._frameKeys.length <= _Spritesheet.BATCH_SIZE) {
				this._processFrames(0);
				this._processAnimations();
				this._parseComplete();
			} else this._nextBatch();
		});
	}
	/**
	* Parse spritesheet from loaded data. This is done synchronously
	* and is only suitable for smaller spritesheets (less than ~1000 frames)
	* or may cause too many Texture within a single process. However, synchronous parsing may be
	* more convenient since the called does not need to be asynchronous and is safe for
	* small-to-medium sized spritesheets.
	*
	* Other than being synchronous, `parseSync` is otherwise identical to `.parse()`.
	*/
	parseSync() {
		this._processFrames(0, true);
		this._processAnimations();
		return this.textures;
	}
	/**
	* Process a batch of frames
	* @param initialFrameIndex - The index of frame to start.
	* @param processAll - if true will process all frames in a single batch, ignoring BATCH_SIZE - this
	* is used for synchronous parsing.
	*/
	_processFrames(initialFrameIndex, processAll = false) {
		let frameIndex = initialFrameIndex;
		const maxFrames = processAll ? Infinity : _Spritesheet.BATCH_SIZE;
		while (frameIndex - initialFrameIndex < maxFrames && frameIndex < this._frameKeys.length) {
			const i = this._frameKeys[frameIndex];
			const data = this._frames[i];
			const rect = data.frame;
			if (rect) {
				let frame = null;
				let trim = null;
				const sourceSize = data.trimmed !== false && data.sourceSize ? data.sourceSize : data.frame;
				const orig = new Rectangle(0, 0, Math.floor(sourceSize.w) / this.resolution, Math.floor(sourceSize.h) / this.resolution);
				if (data.rotated) frame = new Rectangle(Math.floor(rect.x) / this.resolution, Math.floor(rect.y) / this.resolution, Math.floor(rect.h) / this.resolution, Math.floor(rect.w) / this.resolution);
				else frame = new Rectangle(Math.floor(rect.x) / this.resolution, Math.floor(rect.y) / this.resolution, Math.floor(rect.w) / this.resolution, Math.floor(rect.h) / this.resolution);
				if (data.trimmed !== false && data.spriteSourceSize) trim = new Rectangle(Math.floor(data.spriteSourceSize.x) / this.resolution, Math.floor(data.spriteSourceSize.y) / this.resolution, Math.floor(rect.w) / this.resolution, Math.floor(rect.h) / this.resolution);
				this.textures[i] = new Texture({
					source: this.textureSource,
					frame,
					orig,
					trim,
					rotate: data.rotated ? 2 : 0,
					defaultAnchor: data.anchor,
					defaultBorders: data.borders,
					label: i.toString()
				});
			}
			frameIndex++;
		}
	}
	/** Parse animations config. */
	_processAnimations() {
		const animations = this.data.animations || {};
		for (const animName in animations) {
			this.animations[animName] = [];
			for (let i = 0; i < animations[animName].length; i++) {
				const frameName = animations[animName][i];
				this.animations[animName].push(this.textures[frameName]);
			}
		}
	}
	/** The parse has completed. */
	_parseComplete() {
		const callback = this._callback;
		this._callback = null;
		this._batchIndex = 0;
		callback.call(this, this.textures);
	}
	/** Begin the next batch of textures. */
	_nextBatch() {
		this._processFrames(this._batchIndex * _Spritesheet.BATCH_SIZE);
		this._batchIndex++;
		setTimeout(() => {
			if (this._batchIndex * _Spritesheet.BATCH_SIZE < this._frameKeys.length) this._nextBatch();
			else {
				this._processAnimations();
				this._parseComplete();
			}
		}, 0);
	}
	/**
	* Destroy Spritesheet and don't use after this.
	* @param {boolean} [destroyBase=false] - Whether to destroy the base texture as well
	*/
	destroy(destroyBase = false) {
		for (const i in this.textures) this.textures[i].destroy();
		this._frames = null;
		this._frameKeys = null;
		this.data = null;
		this.textures = null;
		if (destroyBase) {
			this._texture?.destroy();
			this.textureSource.destroy();
		}
		this._texture = null;
		this.textureSource = null;
		this.linkedSheets = [];
	}
};
/**
* The maximum number of Textures to build per process.
* @advanced
*/
_Spritesheet.BATCH_SIZE = 1e3;
var Spritesheet = _Spritesheet;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/spritesheet/spritesheetAsset.mjs
var validImages = [
	"jpg",
	"png",
	"jpeg",
	"avif",
	"webp",
	"basis",
	"etc2",
	"bc7",
	"bc6h",
	"bc5",
	"bc4",
	"bc3",
	"bc2",
	"bc1",
	"eac",
	"astc"
];
function getCacheableAssets(keys, asset, ignoreMultiPack) {
	const out = {};
	keys.forEach((key) => {
		out[key] = asset;
	});
	Object.keys(asset.textures).forEach((key) => {
		out[`${asset.cachePrefix}${key}`] = asset.textures[key];
	});
	if (!ignoreMultiPack) {
		const basePath = path.dirname(keys[0]);
		asset.linkedSheets.forEach((item, i) => {
			const out2 = getCacheableAssets([`${basePath}/${asset.data.meta.related_multi_packs[i]}`], item, true);
			Object.assign(out, out2);
		});
	}
	return out;
}
var spritesheetAsset = {
	extension: ExtensionType.Asset,
	/** Handle the caching of the related Spritesheet Textures */
	cache: {
		test: (asset) => asset instanceof Spritesheet,
		getCacheableAssets: (keys, asset) => getCacheableAssets(keys, asset, false)
	},
	/** Resolve the resolution of the asset. */
	resolver: {
		extension: {
			type: ExtensionType.ResolveParser,
			name: "resolveSpritesheet"
		},
		test: (value) => {
			const split = value.split("?")[0].split(".");
			const extension = split.pop();
			const format = split.pop();
			return extension === "json" && validImages.includes(format);
		},
		parse: (value) => {
			const split = value.split(".");
			return {
				resolution: parseFloat(Resolver.RETINA_PREFIX.exec(value)?.[1] ?? "1"),
				format: split[split.length - 2],
				src: value
			};
		}
	},
	/**
	* Loader plugin that parses sprite sheets!
	* once the JSON has been loaded this checks to see if the JSON is spritesheet data.
	* If it is, we load the spritesheets image and parse the data into Spritesheet
	* All textures in the sprite sheet are then added to the cache
	*/
	loader: {
		/** used for deprecation purposes */
		name: "spritesheetLoader",
		id: "spritesheet",
		extension: {
			type: ExtensionType.LoadParser,
			priority: LoaderParserPriority.Normal,
			name: "spritesheetLoader"
		},
		async testParse(asset, options) {
			return path.extname(options.src).toLowerCase() === ".json" && !!asset.frames;
		},
		async parse(asset, options, loader) {
			const { texture: imageTexture, imageFilename, textureOptions, cachePrefix } = options?.data ?? {};
			let basePath = path.dirname(options.src);
			if (basePath && basePath.lastIndexOf("/") !== basePath.length - 1) basePath += "/";
			let texture;
			if (imageTexture instanceof Texture) texture = imageTexture;
			else {
				const imagePath = copySearchParams(basePath + (imageFilename ?? asset.meta.image), options.src);
				texture = (await loader.load([{
					src: imagePath,
					data: textureOptions
				}]))[imagePath];
			}
			const spritesheet = new Spritesheet({
				texture: texture.source,
				data: asset,
				cachePrefix
			});
			await spritesheet.parse();
			const multiPacks = asset?.meta?.related_multi_packs;
			if (Array.isArray(multiPacks)) {
				const promises = [];
				for (const item of multiPacks) {
					if (typeof item !== "string") continue;
					let itemUrl = basePath + item;
					if (options.data?.ignoreMultiPack) continue;
					itemUrl = copySearchParams(itemUrl, options.src);
					promises.push(loader.load({
						src: itemUrl,
						data: {
							textureOptions,
							ignoreMultiPack: true
						}
					}));
				}
				const res = await Promise.all(promises);
				spritesheet.linkedSheets = res;
				res.forEach((item) => {
					item.linkedSheets = [spritesheet].concat(spritesheet.linkedSheets.filter((sp) => sp !== item));
				});
			}
			return spritesheet;
		},
		async unload(spritesheet, _resolvedAsset, loader) {
			await loader.unload(spritesheet.textureSource._sourceOrigin);
			spritesheet.destroy(false);
		}
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/spritesheet/init.mjs
extensions.add(spritesheetAsset);
// ../../node_modules/.bun/earcut@3.2.4/node_modules/earcut/src/earcut.js
/**
* A vertex in a circular doubly linked list representing a polygon ring.
* `prev`/`next` are always linked (set immediately after {@link createNode}), so they're typed
* non-null; `prevZ`/`nextZ` are the z-order list links and are null at the ends.
*
* @typedef {object} Node
* @property {number} i vertex index in the coordinates array
* @property {number} x vertex x coordinate
* @property {number} y vertex y coordinate
* @property {Node} prev previous vertex node in the polygon ring
* @property {Node} next next vertex node in the polygon ring
* @property {number} z z-order curve value; doubles as the owning block index during eliminateHoles
* @property {Node | null} prevZ previous node in z-order
* @property {Node | null} nextZ next node in z-order
*/
/** @type {Set<Node>} */
var steiners = /* @__PURE__ */ new Set();
var filteredOut = false;
/**
* Triangulate a polygon given as a flat array of vertex coordinates.
*
* @param {ArrayLike<number>} data flat array of vertex coordinates
* @param {ArrayLike<number> | null} [holeIndices] indices (in vertices, not coordinates) where each hole ring starts
* @param {number} [dim=2] number of coordinates per vertex in `data`
* @returns {number[]} triangles as triplets of vertex indices into `data`
* @example earcut([10,0, 0,50, 60,60, 70,10]); // [1,0,3, 3,2,1]
*/
function earcut$1(data, holeIndices, dim = 2) {
	const hasHoles = holeIndices && holeIndices.length;
	const outerLen = hasHoles ? holeIndices[0] * dim : data.length;
	if (steiners.size) steiners.clear();
	let outerNode = linkedList(data, 0, outerLen, dim, true);
	/** @type {number[]} */
	const triangles = [];
	if (!outerNode || outerNode.next === outerNode.prev) return triangles;
	let minX = 0, minY = 0, invSize = 0;
	if (hasHoles) outerNode = eliminateHoles(data, holeIndices, outerNode, dim);
	if (data.length > 80 * dim) {
		minX = data[0];
		minY = data[1];
		let maxX = minX;
		let maxY = minY;
		for (let i = dim; i < outerLen; i += dim) {
			const x = data[i];
			const y = data[i + 1];
			if (x < minX) minX = x;
			if (y < minY) minY = y;
			if (x > maxX) maxX = x;
			if (y > maxY) maxY = y;
		}
		invSize = Math.max(maxX - minX, maxY - minY);
		invSize = invSize !== 0 ? 32767 / invSize : 0;
	}
	earcutLinked(outerNode, triangles, minX, minY, invSize);
	return triangles;
}
/** @param {ArrayLike<number>} data @param {number} start @param {number} end @param {number} dim @param {boolean} clockwise @returns {Node | null} */
function linkedList(data, start, end, dim, clockwise) {
	/** @type {Node | null} */
	let last = null;
	if (clockwise === signedArea(data, start, end, dim) > 0) for (let i = start; i < end; i += dim) last = insertNode(i / dim | 0, data[i], data[i + 1], last);
	else for (let i = end - dim; i >= start; i -= dim) last = insertNode(i / dim | 0, data[i], data[i + 1], last);
	if (last && equals(last, last.next)) {
		removeNode(last);
		last = last.next;
	}
	return last;
}
/** @param {Node} start @param {Node} [end] @returns {Node} */
function filterPoints(start, end = start) {
	const full = end === start;
	let p = start, again;
	do {
		again = false;
		if (p !== p.next && (steiners.size === 0 || !steiners.has(p)) && (equals(p, p.next) || area(p.prev, p, p.next) === 0)) {
			if (full || p === end) end = p.prev;
			filteredOut = true;
			removeNode(p);
			p = p.prev;
			again = true;
		} else if (full || p !== end) {
			p = p.next;
			again = !full;
		}
	} while (again || p !== end);
	return end;
}
/** @param {Node} ear @param {number[]} triangles @param {number} minX @param {number} minY @param {number} invSize */
function earcutLinked(ear, triangles, minX, minY, invSize) {
	if (invSize) indexCurve(ear, minX, minY, invSize);
	let stop = ear, cured = false;
	while (ear.prev !== ear.next) {
		const prev = ear.prev;
		/** @type {Node} */
		const next = ear.next;
		if (area(prev, ear, next) < 0 && (invSize ? isEarHashed(ear, minX, minY, invSize) : isEar(ear))) {
			triangles.push(prev.i, ear.i, next.i);
			removeNode(ear);
			ear = next;
			stop = next;
			continue;
		}
		ear = next;
		if (ear === stop) {
			filteredOut = false;
			ear = filterPoints(ear);
			if (filteredOut) {
				stop = ear;
				continue;
			}
			if (!cured) {
				ear = cureLocalIntersections(ear, triangles);
				stop = ear;
				cured = true;
				continue;
			}
			splitEarcut(ear, triangles, minX, minY, invSize);
			break;
		}
	}
}
/** @param {Node} ear @returns {boolean} */
function isEar(ear) {
	const a = ear.prev, b = ear, c = ear.next, ax = a.x, bx = b.x, cx = c.x, ay = a.y, by = b.y, cy = c.y, x0 = Math.min(ax, bx, cx), y0 = Math.min(ay, by, cy), x1 = Math.max(ax, bx, cx), y1 = Math.max(ay, by, cy);
	let p = c.next;
	while (p !== a) {
		if (p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1 && !(ax === p.x && ay === p.y) && pointInTriangle(ax, ay, bx, by, cx, cy, p.x, p.y) && area(p.prev, p, p.next) >= 0) return false;
		p = p.next;
	}
	return true;
}
/** @param {Node} ear @param {number} minX @param {number} minY @param {number} invSize @returns {boolean} */
function isEarHashed(ear, minX, minY, invSize) {
	const a = ear.prev, b = ear, c = ear.next, ax = a.x, bx = b.x, cx = c.x, ay = a.y, by = b.y, cy = c.y, x0 = Math.min(ax, bx, cx), y0 = Math.min(ay, by, cy), x1 = Math.max(ax, bx, cx), y1 = Math.max(ay, by, cy), minZ = zOrder(x0, y0, minX, minY, invSize), maxZ = zOrder(x1, y1, minX, minY, invSize);
	let p = ear.prevZ;
	while (p && p.z >= minZ) {
		if (p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1 && p !== c && !(ax === p.x && ay === p.y) && pointInTriangle(ax, ay, bx, by, cx, cy, p.x, p.y) && area(p.prev, p, p.next) >= 0) return false;
		p = p.prevZ;
	}
	let n = ear.nextZ;
	while (n && n.z <= maxZ) {
		if (n.x >= x0 && n.x <= x1 && n.y >= y0 && n.y <= y1 && n !== c && !(ax === n.x && ay === n.y) && pointInTriangle(ax, ay, bx, by, cx, cy, n.x, n.y) && area(n.prev, n, n.next) >= 0) return false;
		n = n.nextZ;
	}
	return true;
}
/** @param {Node} start @param {number[]} triangles @returns {Node} */
function cureLocalIntersections(start, triangles) {
	let p = start;
	let cured = false;
	do {
		const a = p.prev, b = p.next.next;
		if (intersects(a, p, p.next, b, false) && locallyInside(a, b) && locallyInside(b, a)) {
			triangles.push(a.i, p.i, b.i);
			removeNode(p);
			removeNode(p.next);
			p = start = b;
			cured = true;
		}
		p = p.next;
	} while (p !== start);
	return cured ? filterPoints(p) : p;
}
/** @param {Node} start @param {number[]} triangles @param {number} minX @param {number} minY @param {number} invSize */
function splitEarcut(start, triangles, minX, minY, invSize) {
	let a = start;
	do {
		let b = a.next.next;
		while (b !== a.prev) {
			if (a.i !== b.i && isValidDiagonal(a, b)) {
				let c = splitPolygon(a, b);
				a = filterPoints(a, a.next);
				c = filterPoints(c, c.next);
				earcutLinked(a, triangles, minX, minY, invSize);
				earcutLinked(c, triangles, minX, minY, invSize);
				return;
			}
			b = b.next;
		}
		a = a.next;
	} while (a !== start);
}
var indexActive = false;
/** @param {ArrayLike<number>} data @param {ArrayLike<number>} holeIndices @param {Node} outerNode @param {number} dim @returns {Node} */
function eliminateHoles(data, holeIndices, outerNode, dim) {
	const queue = [];
	for (let i = 0, len = holeIndices.length; i < len; i++) {
		const list = linkedList(data, holeIndices[i] * dim, i < len - 1 ? holeIndices[i + 1] * dim : data.length, dim, false);
		if (list === list.next) steiners.add(list);
		queue.push(getLeftmost(list));
	}
	queue.sort(compareXYSlope);
	buildBlockIndex(data.length / dim, holeIndices.length);
	indexSegment(outerNode, outerNode);
	indexActive = true;
	for (let i = 0; i < queue.length; i++) outerNode = eliminateHole(queue[i], outerNode);
	indexActive = false;
	return filterPoints(outerNode);
}
/** @param {Node} a @param {Node} b @returns {number} */
function compareXYSlope(a, b) {
	return a.x - b.x || a.y - b.y || (a.next.y - a.y) / (a.next.x - a.x) - (b.next.y - b.y) / (b.next.x - b.x);
}
/** @param {Node} hole @param {Node} outerNode @returns {Node} */
function eliminateHole(hole, outerNode) {
	const bridge = findHoleBridge(hole, outerNode);
	if (!bridge) return outerNode;
	const bridgeReverse = splitPolygon(bridge, hole);
	const bridge2 = bridgeReverse.next;
	indexSegment(bridge, bridge2.next);
	filterPoints(bridgeReverse, bridgeReverse.next);
	return filterPoints(bridge, bridge.next);
}
var K = 16;
var blockBBox = /* @__PURE__ */ new Float64Array(0);
var numBlocks = 0;
/** @type {Node[]} */
var blockHead = [];
/** @type {Node[]} */
var blockStop = [];
/** @param {number} maxNodes @param {number} numHoles */
function buildBlockIndex(maxNodes, numHoles) {
	const maxBlocks = Math.ceil((maxNodes + 2 * numHoles) / K) + numHoles + 2;
	if (blockBBox.length < maxBlocks * 4) blockBBox = new Float64Array(maxBlocks * 4);
	numBlocks = 0;
}
/** @param {Node} head @param {Node} stop */
function indexSegment(head, stop) {
	let p = head;
	do {
		const b = numBlocks++;
		blockHead[b] = p;
		let minX = p.x, minY = p.y, maxX = p.x, maxY = p.y;
		let k = 0;
		do {
			const c = p.next;
			p.z = b;
			if (c.x < minX) minX = c.x;
			if (c.x > maxX) maxX = c.x;
			if (c.y < minY) minY = c.y;
			if (c.y > maxY) maxY = c.y;
			p = c;
		} while (++k < K && p !== stop);
		blockStop[b] = p;
		const g = b * 4;
		blockBBox[g] = minX;
		blockBBox[g + 1] = minY;
		blockBBox[g + 2] = maxX;
		blockBBox[g + 3] = maxY;
	} while (p !== stop);
}
/** @param {Node} head @param {Node} tail */
function growBlock(head, tail) {
	const g = head.z * 4;
	if (tail.x < blockBBox[g]) blockBBox[g] = tail.x;
	if (tail.y < blockBBox[g + 1]) blockBBox[g + 1] = tail.y;
	if (tail.x > blockBBox[g + 2]) blockBBox[g + 2] = tail.x;
	if (tail.y > blockBBox[g + 3]) blockBBox[g + 3] = tail.y;
}
/** @param {number} b @returns {Node} */
function liveBlockStop(b) {
	let stop = blockStop[b];
	while (stop.prev.next !== stop) stop = stop.next;
	blockStop[b] = stop;
	return stop;
}
/** @param {number} b @returns {Node} */
function liveBlockHead(b) {
	let head = blockHead[b];
	while (head.prev.next !== head) head = head.next;
	blockHead[b] = head;
	return head;
}
/** @param {Node} hole @param {Node} outerNode @returns {Node | null} */
function findHoleBridge(hole, outerNode) {
	let p = outerNode;
	const hx = hole.x;
	const hy = hole.y;
	let qx = -Infinity;
	/** @type {Node | undefined} */
	let m;
	if (equals(hole, p)) return p;
	for (let b = 0, g = 0; b < numBlocks; b++, g += 4) {
		if (hy < blockBBox[g + 1] || hy > blockBBox[g + 3] || blockBBox[g] > hx || blockBBox[g + 2] <= qx) continue;
		const stop = liveBlockStop(b);
		p = liveBlockHead(b);
		do {
			if (p.prev.next === p) {
				if (equals(hole, p.next)) return p.next;
				else if (hy <= p.y && hy >= p.next.y && p.next.y !== p.y) {
					const x = p.x + (hy - p.y) * (p.next.x - p.x) / (p.next.y - p.y);
					if (x <= hx && x > qx) {
						qx = x;
						m = p.x < p.next.x ? p : p.next;
						if (x === hx) return m;
					}
				}
			}
			p = p.next;
		} while (p !== stop);
	}
	if (!m) return null;
	const mx = m.x;
	const my = m.y;
	const tminY = Math.min(hy, my);
	const tmaxY = Math.max(hy, my);
	let tanMin = Infinity;
	for (let b = 0, g = 0; b < numBlocks; b++, g += 4) {
		if (blockBBox[g + 2] < mx || blockBBox[g] > hx || blockBBox[g + 3] < tminY || blockBBox[g + 1] > tmaxY) continue;
		const stop = liveBlockStop(b);
		p = liveBlockHead(b);
		do {
			if (p.prev.next === p && hx >= p.x && p.x >= mx && hx !== p.x && pointInTriangle(hy < my ? hx : qx, hy, mx, my, hy < my ? qx : hx, hy, p.x, p.y)) {
				const tan = Math.abs(hy - p.y) / (hx - p.x);
				if ((locallyInside(p, hole) || p.y === hy && p.next.y === hy && p.next.x > hx) && (tan < tanMin || tan === tanMin && (p.x > m.x || p.x === m.x && sectorContainsSector(m, p)))) {
					m = p;
					tanMin = tan;
				}
			}
			p = p.next;
		} while (p !== stop);
	}
	return m;
}
/** @param {Node} m @param {Node} p @returns {boolean} */
function sectorContainsSector(m, p) {
	return area(m.prev, m, p.prev) < 0 && area(p.next, m, m.next) < 0;
}
/** @type {Node[]} */
var sortArr = [];
/** @type {Node[]} */
var sortBuf = [];
var zArr = /* @__PURE__ */ new Uint32Array(0);
var zBuf = /* @__PURE__ */ new Uint32Array(0);
var counts = /* @__PURE__ */ new Uint32Array(256);
/** @param {Node} start @param {number} minX @param {number} minY @param {number} invSize */
function indexCurve(start, minX, minY, invSize) {
	let p = start;
	let n = 0;
	do {
		p.z = zOrder(p.x, p.y, minX, minY, invSize);
		sortArr[n++] = p;
		p = p.next;
	} while (p !== start);
	sortNodes(n);
	/** @type {Node | null} */
	let prev = null;
	for (let i = 0; i < n; i++) {
		const node = sortArr[i];
		node.prevZ = prev;
		if (prev) prev.nextZ = node;
		prev = node;
	}
	/** @type {Node} */ prev.nextZ = null;
	sortArr.fill(null, 0, n);
	sortBuf.fill(null, 0, n);
}
/** @param {number} n */
function sortNodes(n) {
	if (n <= 32) {
		for (let i = 1; i < n; i++) {
			const node = sortArr[i], z = node.z;
			let j = i - 1;
			while (j >= 0 && sortArr[j].z > z) {
				sortArr[j + 1] = sortArr[j];
				j--;
			}
			sortArr[j + 1] = node;
		}
		return;
	}
	if (zArr.length < n) {
		zArr = new Uint32Array(n);
		zBuf = new Uint32Array(n);
		sortBuf = new Array(n);
	}
	for (let i = 0; i < n; i++) zArr[i] = sortArr[i].z;
	radixPass(n, sortArr, zArr, sortBuf, zBuf, 0);
	radixPass(n, sortBuf, zBuf, sortArr, zArr, 8);
	radixPass(n, sortArr, zArr, sortBuf, zBuf, 16);
	radixPass(n, sortBuf, zBuf, sortArr, zArr, 24);
}
/** @param {number} n @param {Node[]} src @param {Uint32Array} srcZ @param {Node[]} dst @param {Uint32Array} dstZ @param {number} shift */
function radixPass(n, src, srcZ, dst, dstZ, shift) {
	counts.fill(0);
	for (let i = 0; i < n; i++) counts[srcZ[i] >>> shift & 255]++;
	let sum = 0;
	for (let b = 0; b < 256; b++) {
		const c = counts[b];
		counts[b] = sum;
		sum += c;
	}
	for (let i = 0; i < n; i++) {
		const z = srcZ[i];
		const pos = counts[z >>> shift & 255]++;
		dst[pos] = src[i];
		dstZ[pos] = z;
	}
}
/** @param {number} x @param {number} y @param {number} minX @param {number} minY @param {number} invSize @returns {number} */
function zOrder(x, y, minX, minY, invSize) {
	x = (x - minX) * invSize | 0;
	y = (y - minY) * invSize | 0;
	x = (x | x << 8) & 16711935;
	x = (x | x << 4) & 252645135;
	x = (x | x << 2) & 858993459;
	x = (x | x << 1) & 1431655765;
	y = (y | y << 8) & 16711935;
	y = (y | y << 4) & 252645135;
	y = (y | y << 2) & 858993459;
	y = (y | y << 1) & 1431655765;
	return x | y << 1;
}
/** @param {Node} start @returns {Node} */
function getLeftmost(start) {
	let p = start, leftmost = start;
	do {
		if (p.x < leftmost.x || p.x === leftmost.x && p.y < leftmost.y) leftmost = p;
		p = p.next;
	} while (p !== start);
	return leftmost;
}
/** @param {number} ax @param {number} ay @param {number} bx @param {number} by @param {number} cx @param {number} cy @param {number} px @param {number} py @returns {boolean} */
function pointInTriangle(ax, ay, bx, by, cx, cy, px, py) {
	return (cx - px) * (ay - py) >= (ax - px) * (cy - py) && (ax - px) * (by - py) >= (bx - px) * (ay - py) && (bx - px) * (cy - py) >= (cx - px) * (by - py);
}
/** @param {Node} a @param {Node} b @returns {boolean} true when the diagonal is valid */
function isValidDiagonal(a, b) {
	const zeroLength = equals(a, b) && area(a.prev, a, a.next) > 0 && area(b.prev, b, b.next) > 0;
	return a.next.i !== b.i && (zeroLength || locallyInside(a, b) && locallyInside(b, a) && (area(a.prev, a, b.prev) !== 0 || area(a, b.prev, b) !== 0)) && !intersectsPolygon(a, b) && (zeroLength || middleInside(a, b));
}
/** @param {Node} p @param {Node} q @param {Node} r @returns {number} */
function area(p, q, r) {
	return (q.y - p.y) * (r.x - q.x) - (q.x - p.x) * (r.y - q.y);
}
/** @param {Node} p1 @param {Node} p2 @returns {boolean} */
function equals(p1, p2) {
	return p1.x === p2.x && p1.y === p2.y;
}
/** @param {Node} p1 @param {Node} q1 @param {Node} p2 @param {Node} q2 @param {boolean} [includeBoundary] @returns {boolean} */
function intersects(p1, q1, p2, q2, includeBoundary = true) {
	const o1 = area(p1, q1, p2);
	const o2 = area(p1, q1, q2);
	const o3 = area(p2, q2, p1);
	const o4 = area(p2, q2, q1);
	if ((o1 > 0 && o2 < 0 || o1 < 0 && o2 > 0) && (o3 > 0 && o4 < 0 || o3 < 0 && o4 > 0)) return true;
	if (!includeBoundary) return false;
	if (o1 === 0 && onSegment(p1, p2, q1)) return true;
	if (o2 === 0 && onSegment(p1, q2, q1)) return true;
	if (o3 === 0 && onSegment(p2, p1, q2)) return true;
	if (o4 === 0 && onSegment(p2, q1, q2)) return true;
	return false;
}
/** @param {Node} p @param {Node} q @param {Node} r @returns {boolean} */
function onSegment(p, q, r) {
	return q.x <= Math.max(p.x, r.x) && q.x >= Math.min(p.x, r.x) && q.y <= Math.max(p.y, r.y) && q.y >= Math.min(p.y, r.y);
}
/** @param {Node} a @param {Node} b @returns {boolean} */
function intersectsPolygon(a, b) {
	const minX = Math.min(a.x, b.x);
	const maxX = Math.max(a.x, b.x);
	const minY = Math.min(a.y, b.y);
	const maxY = Math.max(a.y, b.y);
	let p = a;
	do {
		const n = p.next;
		if (p.x > maxX && n.x > maxX || p.x < minX && n.x < minX || p.y > maxY && n.y > maxY || p.y < minY && n.y < minY) {
			p = n;
			continue;
		}
		if (p.i !== a.i && n.i !== a.i && p.i !== b.i && n.i !== b.i && intersects(p, n, a, b)) return true;
		p = n;
	} while (p !== a);
	return false;
}
/** @param {Node} a @param {Node} b @returns {boolean} */
function locallyInside(a, b) {
	return area(a.prev, a, a.next) < 0 ? area(a, b, a.next) >= 0 && area(a, a.prev, b) >= 0 : area(a, b, a.prev) < 0 || area(a, a.next, b) < 0;
}
/** @param {Node} a @param {Node} b @returns {boolean} */
function middleInside(a, b) {
	let p = a;
	let inside = false;
	const px = (a.x + b.x) / 2;
	const py = (a.y + b.y) / 2;
	do {
		const n = p.next;
		if (p.y > py !== n.y > py && px < (n.x - p.x) * (py - p.y) / (n.y - p.y) + p.x) inside = !inside;
		p = n;
	} while (p !== a);
	return inside;
}
/** @param {Node} a @param {Node} b @returns {Node} */
function splitPolygon(a, b) {
	const a2 = createNode(a.i, a.x, a.y), b2 = createNode(b.i, b.x, b.y), an = a.next, bp = b.prev;
	a.next = b;
	b.prev = a;
	a2.next = an;
	an.prev = a2;
	b2.next = a2;
	a2.prev = b2;
	bp.next = b2;
	b2.prev = bp;
	return b2;
}
/** @param {number} i @param {number} x @param {number} y @param {Node | null} last @returns {Node} */
function insertNode(i, x, y, last) {
	const p = createNode(i, x, y);
	if (!last) {
		p.prev = p;
		p.next = p;
	} else {
		p.next = last.next;
		p.prev = last;
		last.next.prev = p;
		last.next = p;
	}
	return p;
}
/** @param {Node} p */
function removeNode(p) {
	p.next.prev = p.prev;
	p.prev.next = p.next;
	if (p.prevZ) p.prevZ.nextZ = p.nextZ;
	if (p.nextZ) p.nextZ.prevZ = p.prevZ;
	if (indexActive) growBlock(p.prev, p.next);
}
/** @param {number} i @param {number} x @param {number} y @returns {Node} */
function createNode(i, x, y) {
	return {
		i,
		x,
		y,
		prev: null,
		next: null,
		z: 0,
		prevZ: null,
		nextZ: null
	};
}
/** @param {ArrayLike<number>} data @param {number} start @param {number} end @param {number} dim @returns {number} */
function signedArea(data, start, end, dim) {
	let sum = 0;
	for (let i = start, j = end - dim; i < end; i += dim) {
		sum += (data[j] - data[i]) * (data[i + 1] + data[j + 1]);
		j = i;
	}
	return sum;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/utils/utils.mjs
var earcut = earcut$1.default || earcut$1;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/utils/browser/isWebGLSupported.mjs
var _isWebGLSupported;
function isWebGLSupported(failIfMajorPerformanceCaveat) {
	if (_isWebGLSupported !== void 0) return _isWebGLSupported;
	_isWebGLSupported = (() => {
		const contextOptions = {
			stencil: true,
			failIfMajorPerformanceCaveat: failIfMajorPerformanceCaveat ?? AbstractRenderer.defaultOptions.failIfMajorPerformanceCaveat
		};
		try {
			if (!DOMAdapter.get().getWebGLRenderingContext()) return false;
			let gl = DOMAdapter.get().createCanvas().getContext("webgl", contextOptions);
			const success = !!gl?.getContextAttributes()?.stencil;
			if (gl) {
				const loseContext = gl.getExtension("WEBGL_lose_context");
				if (loseContext) loseContext.loseContext();
			}
			gl = null;
			return success;
		} catch (_e) {
			return false;
		}
	})();
	return _isWebGLSupported;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/utils/browser/isWebGPUSupported.mjs
var _isWebGPUSupported;
async function isWebGPUSupported(options = {}) {
	if (_isWebGPUSupported !== void 0) return _isWebGPUSupported;
	_isWebGPUSupported = await (async () => {
		const gpu = DOMAdapter.get().getNavigator().gpu;
		if (!gpu) return false;
		try {
			await (await gpu.requestAdapter(options)).requestDevice();
			return true;
		} catch (_e) {
			return false;
		}
	})();
	return _isWebGPUSupported;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/autoDetectRenderer.mjs
var renderPriority = [
	"webgl",
	"webgpu",
	"canvas"
];
async function autoDetectRenderer(options) {
	let preferredOrder = [];
	if (options.preference) {
		if (Array.isArray(options.preference)) preferredOrder = options.preference.slice();
		else {
			preferredOrder.push(options.preference);
			renderPriority.forEach((item) => {
				if (item !== options.preference) preferredOrder.push(item);
			});
		}
	} else preferredOrder = renderPriority.slice();
	let RendererClass;
	let finalOptions = {};
	for (let i = 0; i < preferredOrder.length; i++) {
		const rendererType = preferredOrder[i];
		if (rendererType === "webgpu" && await isWebGPUSupported()) {
			const { WebGPURenderer } = await Promise.resolve().then(() => WebGPURenderer_exports);
			RendererClass = WebGPURenderer;
			finalOptions = {
				...options,
				...options.webgpu
			};
			break;
		} else if (rendererType === "webgl" && isWebGLSupported(options.failIfMajorPerformanceCaveat ?? AbstractRenderer.defaultOptions.failIfMajorPerformanceCaveat)) {
			const { WebGLRenderer } = await Promise.resolve().then(() => WebGLRenderer_exports);
			RendererClass = WebGLRenderer;
			finalOptions = {
				...options,
				...options.webgl
			};
			break;
		} else if (rendererType === "canvas") {
			const { CanvasRenderer } = await Promise.resolve().then(() => CanvasRenderer_exports);
			RendererClass = CanvasRenderer;
			finalOptions = {
				...options,
				...options.canvasOptions
			};
			break;
		}
	}
	delete finalOptions.webgpu;
	delete finalOptions.webgl;
	delete finalOptions.canvasOptions;
	if (!RendererClass) throw new Error("No available renderer for the current environment");
	const renderer = new RendererClass();
	await renderer.init(finalOptions);
	return renderer;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/app/ResizePlugin.mjs
var ResizePlugin = class {
	/**
	* Initialize the plugin with scope of application instance
	* @private
	* @param {object} [options] - See application options
	*/
	static init(options) {
		Object.defineProperty(this, "resizeTo", {
			configurable: true,
			set(dom) {
				globalThis.removeEventListener("resize", this.queueResize);
				this._resizeTo = dom;
				if (dom) {
					globalThis.addEventListener("resize", this.queueResize);
					this.resize();
				}
			},
			get() {
				return this._resizeTo;
			}
		});
		this.queueResize = () => {
			if (!this._resizeTo) return;
			this._cancelResize();
			this._resizeId = requestAnimationFrame(() => this.resize());
		};
		this._cancelResize = () => {
			if (this._resizeId) {
				cancelAnimationFrame(this._resizeId);
				this._resizeId = null;
			}
		};
		this.resize = () => {
			if (!this._resizeTo) return;
			this._cancelResize();
			let width;
			let height;
			if (this._resizeTo === globalThis.window) {
				width = globalThis.innerWidth;
				height = globalThis.innerHeight;
			} else {
				const { clientWidth, clientHeight } = this._resizeTo;
				width = clientWidth;
				height = clientHeight;
			}
			this.renderer.resize(width, height);
			this.render();
		};
		this._resizeId = null;
		this._resizeTo = null;
		this.resizeTo = options.resizeTo || null;
	}
	/**
	* Clean up the ticker, scoped to application
	* @private
	*/
	static destroy() {
		globalThis.removeEventListener("resize", this.queueResize);
		this._cancelResize();
		this._cancelResize = null;
		this.queueResize = null;
		this.resizeTo = null;
		this.resize = null;
	}
};
/** @ignore */
ResizePlugin.extension = ExtensionType.Application;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/app/TickerPlugin.mjs
var TickerPlugin = class {
	/**
	* Initialize the plugin with scope of application instance
	* @private
	* @param {object} [options] - See application options
	*/
	static init(options) {
		options = Object.assign({
			autoStart: true,
			sharedTicker: false
		}, options);
		Object.defineProperty(this, "ticker", {
			configurable: true,
			set(ticker) {
				if (this._ticker) this._ticker.remove(this.render, this);
				this._ticker = ticker;
				if (ticker) ticker.add(this.render, this, UPDATE_PRIORITY.LOW);
			},
			get() {
				return this._ticker;
			}
		});
		this.stop = () => {
			this._ticker.stop();
		};
		this.start = () => {
			this._ticker.start();
		};
		this._ticker = null;
		this.ticker = options.sharedTicker ? Ticker.shared : new Ticker();
		if (options.autoStart) this.start();
	}
	/**
	* Clean up the ticker, scoped to application.
	* @private
	*/
	static destroy() {
		if (this._ticker) {
			const oldTicker = this._ticker;
			this.ticker = null;
			oldTicker.destroy();
		}
	}
};
/** @ignore */
TickerPlugin.extension = ExtensionType.Application;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/app/init.mjs
extensions.add(ResizePlugin);
extensions.add(TickerPlugin);
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/app/Application.mjs
var _Application = class _Application {
	constructor(...args) {
		/**
		* The root display container for your application.
		* All visual elements should be added to this container or its children.
		* @example
		* ```js
		* // Create a sprite and add it to the stage
		* const sprite = Sprite.from('image.png');
		* app.stage.addChild(sprite);
		*
		* // Create a container for grouping objects
		* const container = new Container();
		* app.stage.addChild(container);
		* ```
		*/
		this.stage = new Container();
		if (args[0] !== void 0) deprecation(v8_0_0, "Application constructor options are deprecated, please use Application.init() instead.");
	}
	/**
	* Initializes the PixiJS application with the specified options.
	*
	* This method must be called after creating a new Application instance.
	* @param options - Configuration options for the application and renderer
	* @returns A promise that resolves when initialization is complete
	* @example
	* ```js
	* const app = new Application();
	*
	* // Initialize with custom options
	* await app.init({
	*     width: 800,
	*     height: 600,
	*     backgroundColor: 0x1099bb,
	*     preference: 'webgl', // or 'webgpu'
	* });
	* ```
	*/
	async init(options) {
		options = { ...options };
		this.stage || (this.stage = new Container());
		this.renderer = await autoDetectRenderer(options);
		_Application._plugins.forEach((plugin) => {
			plugin.init.call(this, options);
		});
	}
	/**
	* Renders the current stage to the screen.
	*
	* When using the default setup with {@link TickerPlugin} (enabled by default), you typically don't need to call
	* this method directly as rendering is handled automatically.
	*
	* Only use this method if you've disabled the {@link TickerPlugin} or need custom
	* render timing control.
	* @example
	* ```js
	* // Example 1: Default setup (TickerPlugin handles rendering)
	* const app = new Application();
	* await app.init();
	* // No need to call render() - TickerPlugin handles it
	*
	* // Example 2: Custom rendering loop (if TickerPlugin is disabled)
	* const app = new Application();
	* await app.init({ autoStart: false }); // Disable automatic rendering
	*
	* function animate() {
	*     app.render();
	*     requestAnimationFrame(animate);
	* }
	* animate();
	* ```
	*/
	render() {
		this.renderer.render({ container: this.stage });
	}
	/**
	* Reference to the renderer's canvas element. This is the HTML element
	* that displays your application's graphics.
	* @readonly
	* @type {HTMLCanvasElement}
	* @example
	* ```js
	* // Create a new application
	* const app = new Application();
	* // Initialize the application
	* await app.init({...});
	* // Add canvas to the page
	* document.body.appendChild(app.canvas);
	*
	* // Access the canvas directly
	* console.log(app.canvas); // HTMLCanvasElement
	* ```
	*/
	get canvas() {
		return this.renderer.canvas;
	}
	/**
	* Reference to the renderer's canvas element.
	* @type {HTMLCanvasElement}
	* @deprecated since 8.0.0
	* @see {@link Application#canvas}
	*/
	get view() {
		deprecation(v8_0_0, "Application.view is deprecated, please use Application.canvas instead.");
		return this.renderer.canvas;
	}
	/**
	* Reference to the renderer's screen rectangle. This represents the visible area of your application.
	*
	* It's commonly used for:
	* - Setting filter areas for full-screen effects
	* - Defining hit areas for screen-wide interaction
	* - Determining the visible bounds of your application
	* @readonly
	* @example
	* ```js
	* // Use as filter area for a full-screen effect
	* const blurFilter = new BlurFilter();
	* sprite.filterArea = app.screen;
	*
	* // Use as hit area for screen-wide interaction
	* const screenSprite = new Sprite();
	* screenSprite.hitArea = app.screen;
	*
	* // Get screen dimensions
	* console.log(app.screen.width, app.screen.height);
	* ```
	* @see {@link Rectangle} For all available properties and methods
	*/
	get screen() {
		return this.renderer.screen;
	}
	/**
	* Get the html div element that holds all DOM Container elements.
	* @readonly
	* @type {HTMLDivElement}
	*/
	get domContainerRoot() {
		return this.renderer.renderPipes.dom?._domElement;
	}
	/**
	* Destroys the application and all of its resources.
	*
	* This method should be called when you want to completely
	* clean up the application and free all associated memory.
	* @param rendererDestroyOptions - Options for destroying the renderer:
	*  - `false` or `undefined`: Preserves the canvas element (default)
	*  - `true`: Removes the canvas element
	*  - `{ removeView: boolean }`: Object with removeView property to control canvas removal
	* @param options - Options for destroying the application:
	*  - `false` or `undefined`: Basic cleanup (default)
	*  - `true`: Complete cleanup including children
	*  - Detailed options object:
	*    - `children`: Remove children
	*    - `texture`: Destroy textures
	*    - `textureSource`: Destroy texture sources
	*    - `context`: Destroy WebGL context
	* @example
	* ```js
	* // Basic cleanup
	* app.destroy();
	*
	* // Remove canvas and do complete cleanup
	* app.destroy(true, true);
	*
	* // Remove canvas with explicit options
	* app.destroy({ removeView: true }, true);
	*
	* // Detailed cleanup with specific options
	* app.destroy(
	*     { removeView: true },
	*     {
	*         children: true,
	*         texture: true,
	*         textureSource: true,
	*         context: true
	*     }
	* );
	* ```
	* > [!WARNING] After calling destroy, the application instance should no longer be used.
	* > All properties will be null and further operations will throw errors.
	*/
	destroy(rendererDestroyOptions = false, options = false) {
		const plugins = _Application._plugins.slice(0);
		plugins.reverse();
		plugins.forEach((plugin) => {
			plugin.destroy.call(this);
		});
		this.stage.destroy(options);
		this.stage = null;
		this.renderer.destroy(rendererDestroyOptions);
		this.renderer = null;
	}
};
/**
* Collection of installed plugins.
* @internal
*/
_Application._plugins = [];
var Application = _Application;
extensions.handleByList(ExtensionType.Application, Application._plugins);
extensions.add(ApplicationInitHook);
// ../../node_modules/.bun/parse-svg-path@0.2.0/node_modules/parse-svg-path/dist/index.mjs
/** Number of numeric arguments each SVG path command expects (lowercase keys). */
var length = {
	a: 7,
	c: 6,
	h: 1,
	l: 2,
	m: 2,
	q: 4,
	s: 4,
	t: 2,
	v: 1,
	z: 0
};
/** Matches a single path command letter followed by its raw argument string. */
var segment = /([astvzqmhlc])([^astvzqmhlc]*)/gi;
/** Matches a single numeric token, including negatives, decimals, and scientific notation. */
var number = /-?[0-9]*\.?[0-9]+(?:e[-+]?\d+)?/gi;
/**
* Parse an SVG path `d` attribute string into an array of commands.
*
* Each command is a tuple of `[letter, ...args]`. Relative commands use
* lowercase letters; absolute commands use uppercase. An implicit `lineto`
* is inserted after the first coordinate pair of a `moveto` with extra args,
* per the SVG spec.
*
* @param path - The raw SVG path data string (e.g. `"M0,0 L10,10 Z"`).
* @returns Array of parsed commands.
* @throws {Error} if a command has fewer arguments than expected.
*/
function parse(path) {
	const data = [];
	path.replace(segment, (_, cmd, args) => {
		let type = cmd.toLowerCase();
		let command = cmd;
		const values = parseValues(args);
		if (type === "m" && values.length > 2) {
			data.push([command, ...values.splice(0, 2)]);
			type = "l";
			command = command === "m" ? "l" : "L";
		}
		while (true) {
			if (values.length === length[type]) {
				data.push([command, ...values]);
				return "";
			}
			if (values.length < length[type]) throw new Error("malformed path data");
			data.push([command, ...values.splice(0, length[type])]);
		}
	});
	return data;
}
/** Extract all numeric tokens from a raw argument string. */
function parseValues(args) {
	const numbers = args.match(number);
	return numbers ? numbers.map(Number) : [];
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/svg/parseSVGPath.mjs
function parseSVGPath(svgPath, path) {
	const commands = parse(svgPath);
	const subpaths = [];
	let currentSubPath = null;
	let lastX = 0;
	let lastY = 0;
	for (let i = 0; i < commands.length; i++) {
		const command = commands[i];
		const type = command[0];
		const data = command;
		switch (type) {
			case "M":
				lastX = data[1];
				lastY = data[2];
				path.moveTo(lastX, lastY);
				break;
			case "m":
				lastX += data[1];
				lastY += data[2];
				path.moveTo(lastX, lastY);
				break;
			case "H":
				lastX = data[1];
				path.lineTo(lastX, lastY);
				break;
			case "h":
				lastX += data[1];
				path.lineTo(lastX, lastY);
				break;
			case "V":
				lastY = data[1];
				path.lineTo(lastX, lastY);
				break;
			case "v":
				lastY += data[1];
				path.lineTo(lastX, lastY);
				break;
			case "L":
				lastX = data[1];
				lastY = data[2];
				path.lineTo(lastX, lastY);
				break;
			case "l":
				lastX += data[1];
				lastY += data[2];
				path.lineTo(lastX, lastY);
				break;
			case "C":
				lastX = data[5];
				lastY = data[6];
				path.bezierCurveTo(data[1], data[2], data[3], data[4], lastX, lastY);
				break;
			case "c":
				path.bezierCurveTo(lastX + data[1], lastY + data[2], lastX + data[3], lastY + data[4], lastX + data[5], lastY + data[6]);
				lastX += data[5];
				lastY += data[6];
				break;
			case "S":
				lastX = data[3];
				lastY = data[4];
				path.bezierCurveToShort(data[1], data[2], lastX, lastY);
				break;
			case "s":
				path.bezierCurveToShort(lastX + data[1], lastY + data[2], lastX + data[3], lastY + data[4]);
				lastX += data[3];
				lastY += data[4];
				break;
			case "Q":
				lastX = data[3];
				lastY = data[4];
				path.quadraticCurveTo(data[1], data[2], lastX, lastY);
				break;
			case "q":
				path.quadraticCurveTo(lastX + data[1], lastY + data[2], lastX + data[3], lastY + data[4]);
				lastX += data[3];
				lastY += data[4];
				break;
			case "T":
				lastX = data[1];
				lastY = data[2];
				path.quadraticCurveToShort(lastX, lastY);
				break;
			case "t":
				lastX += data[1];
				lastY += data[2];
				path.quadraticCurveToShort(lastX, lastY);
				break;
			case "A":
				lastX = data[6];
				lastY = data[7];
				path.arcToSvg(data[1], data[2], data[3], data[4], data[5], lastX, lastY);
				break;
			case "a":
				lastX += data[6];
				lastY += data[7];
				path.arcToSvg(data[1], data[2], data[3], data[4], data[5], lastX, lastY);
				break;
			case "Z":
			case "z":
				path.closePath();
				if (subpaths.length > 0) {
					currentSubPath = subpaths.pop();
					if (currentSubPath) {
						lastX = currentSubPath.startX;
						lastY = currentSubPath.startY;
					} else {
						lastX = 0;
						lastY = 0;
					}
				}
				currentSubPath = null;
				break;
			default: warn(`Unknown SVG path command: ${type}`);
		}
		if (type !== "Z" && type !== "z") {
			if (currentSubPath === null) {
				currentSubPath = {
					startX: lastX,
					startY: lastY
				};
				subpaths.push(currentSubPath);
			}
		}
	}
	return path;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/maths/shapes/Circle.mjs
var Circle = class Circle {
	/**
	* @param x - The X coordinate of the center of this circle
	* @param y - The Y coordinate of the center of this circle
	* @param radius - The radius of the circle
	*/
	constructor(x = 0, y = 0, radius = 0) {
		/**
		* The type of the object, mainly used to avoid `instanceof` checks.
		* @example
		* ```ts
		* // Check shape type
		* const shape = new Circle(0, 0, 50);
		* console.log(shape.type); // 'circle'
		*
		* // Use in type guards
		* if (shape.type === 'circle') {
		*     console.log(shape.radius);
		* }
		* ```
		* @remarks
		* - Used for shape type checking
		* - More efficient than instanceof
		* - Read-only property
		* @readonly
		* @default 'circle'
		* @see {@link SHAPE_PRIMITIVE} For all shape types
		* @see {@link ShapePrimitive} For shape interface
		*/
		this.type = "circle";
		this.x = x;
		this.y = y;
		this.radius = radius;
	}
	/**
	* Creates a clone of this Circle instance.
	* @example
	* ```ts
	* // Basic circle cloning
	* const original = new Circle(100, 100, 50);
	* const copy = original.clone();
	*
	* // Clone and modify
	* const modified = original.clone();
	* modified.radius = 75;
	*
	* // Verify independence
	* console.log(original.radius); // 50
	* console.log(modified.radius); // 75
	* ```
	* @returns A copy of the Circle
	* @see {@link Circle.copyFrom} For copying into existing circle
	* @see {@link Circle.copyTo} For copying to another circle
	*/
	clone() {
		return new Circle(this.x, this.y, this.radius);
	}
	/**
	* Checks whether the x and y coordinates given are contained within this circle.
	*
	* Uses the distance formula to determine if a point is inside the circle's radius.
	*
	* Commonly used for hit testing in PixiJS events and graphics.
	* @example
	* ```ts
	* // Basic containment check
	* const circle = new Circle(100, 100, 50);
	* const isInside = circle.contains(120, 120);
	*
	* // Check mouse position
	* const circle = new Circle(0, 0, 100);
	* container.hitArea = circle;
	* container.on('pointermove', (e) => {
	*     // only called if pointer is within circle
	* });
	* ```
	* @param x - The X coordinate of the point to test
	* @param y - The Y coordinate of the point to test
	* @returns Whether the x/y coordinates are within this Circle
	* @see {@link Circle.strokeContains} For checking stroke intersection
	* @see {@link Circle.getBounds} For getting bounding box
	*/
	contains(x, y) {
		if (this.radius <= 0) return false;
		const r2 = this.radius * this.radius;
		let dx = this.x - x;
		let dy = this.y - y;
		dx *= dx;
		dy *= dy;
		return dx + dy <= r2;
	}
	/**
	* Checks whether the x and y coordinates given are contained within this circle including the stroke.
	* @example
	* ```ts
	* // Basic stroke check
	* const circle = new Circle(100, 100, 50);
	* const isOnStroke = circle.strokeContains(150, 100, 4); // 4px line width
	*
	* // Check with different alignments
	* const innerStroke = circle.strokeContains(150, 100, 4, 1);   // Inside
	* const centerStroke = circle.strokeContains(150, 100, 4, 0.5); // Centered
	* const outerStroke = circle.strokeContains(150, 100, 4, 0);   // Outside
	* ```
	* @param x - The X coordinate of the point to test
	* @param y - The Y coordinate of the point to test
	* @param width - The width of the line to check
	* @param alignment - The alignment of the stroke, 0.5 by default
	* @returns Whether the x/y coordinates are within this Circle's stroke
	* @see {@link Circle.contains} For checking fill containment
	* @see {@link Circle.getBounds} For getting stroke bounds
	*/
	strokeContains(x, y, width, alignment = .5) {
		if (this.radius === 0) return false;
		const dx = this.x - x;
		const dy = this.y - y;
		const radius = this.radius;
		const outerWidth = (1 - alignment) * width;
		const distance = Math.sqrt(dx * dx + dy * dy);
		return distance <= radius + outerWidth && distance > radius - (width - outerWidth);
	}
	/**
	* Returns the framing rectangle of the circle as a Rectangle object.
	* @example
	* ```ts
	* // Basic bounds calculation
	* const circle = new Circle(100, 100, 50);
	* const bounds = circle.getBounds();
	* // bounds: x=50, y=50, width=100, height=100
	*
	* // Reuse existing rectangle
	* const rect = new Rectangle();
	* circle.getBounds(rect);
	* ```
	* @param out - Optional Rectangle object to store the result
	* @returns The framing rectangle
	* @see {@link Rectangle} For rectangle properties
	* @see {@link Circle.contains} For point containment
	*/
	getBounds(out) {
		out || (out = new Rectangle());
		out.x = this.x - this.radius;
		out.y = this.y - this.radius;
		out.width = this.radius * 2;
		out.height = this.radius * 2;
		return out;
	}
	/**
	* Copies another circle to this one.
	* @example
	* ```ts
	* // Basic copying
	* const source = new Circle(100, 100, 50);
	* const target = new Circle();
	* target.copyFrom(source);
	* ```
	* @param circle - The circle to copy from
	* @returns Returns itself
	* @see {@link Circle.copyTo} For copying to another circle
	* @see {@link Circle.clone} For creating new circle copy
	*/
	copyFrom(circle) {
		this.x = circle.x;
		this.y = circle.y;
		this.radius = circle.radius;
		return this;
	}
	/**
	* Copies this circle to another one.
	* @example
	* ```ts
	* // Basic copying
	* const source = new Circle(100, 100, 50);
	* const target = new Circle();
	* source.copyTo(target);
	* ```
	* @param circle - The circle to copy to
	* @returns Returns given parameter
	* @see {@link Circle.copyFrom} For copying from another circle
	* @see {@link Circle.clone} For creating new circle copy
	*/
	copyTo(circle) {
		circle.copyFrom(this);
		return circle;
	}
	toString() {
		return `[pixi.js/math:Circle x=${this.x} y=${this.y} radius=${this.radius}]`;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/maths/shapes/Ellipse.mjs
var Ellipse = class Ellipse {
	/**
	* @param x - The X coordinate of the center of this ellipse
	* @param y - The Y coordinate of the center of this ellipse
	* @param halfWidth - The half width of this ellipse
	* @param halfHeight - The half height of this ellipse
	*/
	constructor(x = 0, y = 0, halfWidth = 0, halfHeight = 0) {
		/**
		* The type of the object, mainly used to avoid `instanceof` checks
		* @example
		* ```ts
		* // Check shape type
		* const shape = new Ellipse(0, 0, 50, 25);
		* console.log(shape.type); // 'ellipse'
		*
		* // Use in type guards
		* if (shape.type === 'ellipse') {
		*     console.log(shape.halfWidth, shape.halfHeight);
		* }
		* ```
		* @readonly
		* @default 'ellipse'
		* @see {@link SHAPE_PRIMITIVE} For all shape types
		*/
		this.type = "ellipse";
		this.x = x;
		this.y = y;
		this.halfWidth = halfWidth;
		this.halfHeight = halfHeight;
	}
	/**
	* Creates a clone of this Ellipse instance.
	* @example
	* ```ts
	* // Basic cloning
	* const original = new Ellipse(100, 100, 50, 25);
	* const copy = original.clone();
	*
	* // Clone and modify
	* const modified = original.clone();
	* modified.halfWidth *= 2;
	* modified.halfHeight *= 2;
	*
	* // Verify independence
	* console.log(original.halfWidth);  // 50
	* console.log(modified.halfWidth);  // 100
	* ```
	* @returns A copy of the ellipse
	* @see {@link Ellipse.copyFrom} For copying into existing ellipse
	* @see {@link Ellipse.copyTo} For copying to another ellipse
	*/
	clone() {
		return new Ellipse(this.x, this.y, this.halfWidth, this.halfHeight);
	}
	/**
	* Checks whether the x and y coordinates given are contained within this ellipse.
	* Uses normalized coordinates and the ellipse equation to determine containment.
	* @example
	* ```ts
	* // Basic containment check
	* const ellipse = new Ellipse(100, 100, 50, 25);
	* const isInside = ellipse.contains(120, 110);
	* ```
	* @remarks
	* - Uses ellipse equation (x²/a² + y²/b² ≤ 1)
	* - Returns false if dimensions are 0 or negative
	* - Normalized to center (0,0) for calculation
	* @param x - The X coordinate of the point to test
	* @param y - The Y coordinate of the point to test
	* @returns Whether the x/y coords are within this ellipse
	* @see {@link Ellipse.strokeContains} For checking stroke intersection
	* @see {@link Ellipse.getBounds} For getting containing rectangle
	*/
	contains(x, y) {
		if (this.halfWidth <= 0 || this.halfHeight <= 0) return false;
		let normx = (x - this.x) / this.halfWidth;
		let normy = (y - this.y) / this.halfHeight;
		normx *= normx;
		normy *= normy;
		return normx + normy <= 1;
	}
	/**
	* Checks whether the x and y coordinates given are contained within this ellipse including stroke.
	* @example
	* ```ts
	* // Basic stroke check
	* const ellipse = new Ellipse(100, 100, 50, 25);
	* const isOnStroke = ellipse.strokeContains(150, 100, 4); // 4px line width
	*
	* // Check with different alignments
	* const innerStroke = ellipse.strokeContains(150, 100, 4, 1);   // Inside
	* const centerStroke = ellipse.strokeContains(150, 100, 4, 0.5); // Centered
	* const outerStroke = ellipse.strokeContains(150, 100, 4, 0);   // Outside
	* ```
	* @remarks
	* - Uses normalized ellipse equations
	* - Considers stroke alignment
	* - Returns false if dimensions are 0
	* - A stroke wider than the shape covers it entirely, leaving no unstroked interior
	* @param x - The X coordinate of the point to test
	* @param y - The Y coordinate of the point to test
	* @param strokeWidth - The width of the line to check
	* @param alignment - The alignment of the stroke (1 = inner, 0.5 = centered, 0 = outer)
	* @returns Whether the x/y coords are within this ellipse's stroke
	* @see {@link Ellipse.contains} For checking fill containment
	* @see {@link Ellipse.getBounds} For getting stroke bounds
	*/
	strokeContains(x, y, strokeWidth, alignment = .5) {
		const { halfWidth, halfHeight } = this;
		if (halfWidth <= 0 || halfHeight <= 0) return false;
		const strokeOuterWidth = strokeWidth * (1 - alignment);
		const strokeInnerWidth = strokeWidth - strokeOuterWidth;
		const innerHorizontal = halfWidth - strokeInnerWidth;
		const innerVertical = halfHeight - strokeInnerWidth;
		const outerHorizontal = halfWidth + strokeOuterWidth;
		const outerVertical = halfHeight + strokeOuterWidth;
		const normalizedX = x - this.x;
		const normalizedY = y - this.y;
		if (normalizedX * normalizedX / (outerHorizontal * outerHorizontal) + normalizedY * normalizedY / (outerVertical * outerVertical) > 1) return false;
		if (innerHorizontal <= 0 || innerVertical <= 0) return true;
		return normalizedX * normalizedX / (innerHorizontal * innerHorizontal) + normalizedY * normalizedY / (innerVertical * innerVertical) > 1;
	}
	/**
	* Returns the framing rectangle of the ellipse as a Rectangle object.
	* @example
	* ```ts
	* // Basic bounds calculation
	* const ellipse = new Ellipse(100, 100, 50, 25);
	* const bounds = ellipse.getBounds();
	* // bounds: x=50, y=75, width=100, height=50
	*
	* // Reuse existing rectangle
	* const rect = new Rectangle();
	* ellipse.getBounds(rect);
	* ```
	* @remarks
	* - Creates Rectangle if none provided
	* - Top-left is (x-halfWidth, y-halfHeight)
	* - Width is halfWidth * 2
	* - Height is halfHeight * 2
	* @param out - Optional Rectangle object to store the result
	* @returns The framing rectangle
	* @see {@link Rectangle} For rectangle properties
	* @see {@link Ellipse.contains} For checking if a point is inside
	*/
	getBounds(out) {
		out || (out = new Rectangle());
		out.x = this.x - this.halfWidth;
		out.y = this.y - this.halfHeight;
		out.width = this.halfWidth * 2;
		out.height = this.halfHeight * 2;
		return out;
	}
	/**
	* Copies another ellipse to this one.
	* @example
	* ```ts
	* // Basic copying
	* const source = new Ellipse(100, 100, 50, 25);
	* const target = new Ellipse();
	* target.copyFrom(source);
	* ```
	* @param ellipse - The ellipse to copy from
	* @returns Returns itself
	* @see {@link Ellipse.copyTo} For copying to another ellipse
	* @see {@link Ellipse.clone} For creating new ellipse copy
	*/
	copyFrom(ellipse) {
		this.x = ellipse.x;
		this.y = ellipse.y;
		this.halfWidth = ellipse.halfWidth;
		this.halfHeight = ellipse.halfHeight;
		return this;
	}
	/**
	* Copies this ellipse to another one.
	* @example
	* ```ts
	* // Basic copying
	* const source = new Ellipse(100, 100, 50, 25);
	* const target = new Ellipse();
	* source.copyTo(target);
	* ```
	* @param ellipse - The ellipse to copy to
	* @returns Returns given parameter
	* @see {@link Ellipse.copyFrom} For copying from another ellipse
	* @see {@link Ellipse.clone} For creating new ellipse copy
	*/
	copyTo(ellipse) {
		ellipse.copyFrom(this);
		return ellipse;
	}
	toString() {
		return `[pixi.js/math:Ellipse x=${this.x} y=${this.y} halfWidth=${this.halfWidth} halfHeight=${this.halfHeight}]`;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/maths/misc/getOrientationOfPoints.mjs
function getOrientationOfPoints(points) {
	const m = points.length;
	if (m < 6) return 1;
	let area = 0;
	for (let i = 0, x1 = points[m - 2], y1 = points[m - 1]; i < m; i += 2) {
		const x2 = points[i];
		const y2 = points[i + 1];
		area += (x2 - x1) * (y2 + y1);
		x1 = x2;
		y1 = y2;
	}
	if (area < 0) return -1;
	return 1;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/maths/misc/squaredDistanceToLineSegment.mjs
function squaredDistanceToLineSegment(x, y, x1, y1, x2, y2) {
	const a = x - x1;
	const b = y - y1;
	const c = x2 - x1;
	const d = y2 - y1;
	const dot = a * c + b * d;
	const lenSq = c * c + d * d;
	let param = -1;
	if (lenSq !== 0) param = dot / lenSq;
	let xx;
	let yy;
	if (param < 0) {
		xx = x1;
		yy = y1;
	} else if (param > 1) {
		xx = x2;
		yy = y2;
	} else {
		xx = x1 + param * c;
		yy = y1 + param * d;
	}
	const dx = x - xx;
	const dy = y - yy;
	return dx * dx + dy * dy;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/maths/shapes/Polygon.mjs
var tempRect$2;
var tempRect2;
var Polygon = class Polygon {
	/**
	* @param points - This can be an array of Points
	*  that form the polygon, a flat array of numbers that will be interpreted as [x,y, x,y, ...], or
	*  the arguments passed can be all the points of the polygon e.g.
	*  `new Polygon(new Point(), new Point(), ...)`, or the arguments passed can be flat
	*  x,y values e.g. `new Polygon(x,y, x,y, x,y, ...)` where `x` and `y` are Numbers.
	*/
	constructor(...points) {
		/**
		* The type of the object, mainly used to avoid `instanceof` checks
		* @example
		* ```ts
		* // Check shape type
		* const shape = new Polygon([0, 0, 100, 0, 50, 100]);
		* console.log(shape.type); // 'polygon'
		*
		* // Use in type guards
		* if (shape.type === 'polygon') {
		*     // TypeScript knows this is a Polygon
		*     console.log(shape.points.length);
		* }
		* ```
		* @readonly
		* @default 'polygon'
		* @see {@link SHAPE_PRIMITIVE} For all shape types
		*/
		this.type = "polygon";
		let flat = Array.isArray(points[0]) ? points[0] : points;
		if (typeof flat[0] !== "number") {
			const p = [];
			for (let i = 0, il = flat.length; i < il; i++) p.push(flat[i].x, flat[i].y);
			flat = p;
		}
		this.points = flat;
		this.closePath = true;
	}
	/**
	* Determines whether the polygon's points are arranged in a clockwise direction.
	* Uses the shoelace formula (surveyor's formula) to calculate the signed area.
	*
	* A positive area indicates clockwise winding, while negative indicates counter-clockwise.
	*
	* The formula sums up the cross products of adjacent vertices:
	* For each pair of adjacent points (x1,y1) and (x2,y2), we calculate (x1*y2 - x2*y1)
	* The final sum divided by 2 gives the signed area - positive for clockwise.
	* @example
	* ```ts
	* // Check polygon winding
	* const polygon = new Polygon([0, 0, 100, 0, 50, 100]);
	* console.log(polygon.isClockwise()); // Check direction
	*
	* // Use in path construction
	* const hole = new Polygon([25, 25, 75, 25, 75, 75, 25, 75]);
	* if (hole.isClockwise() === shape.isClockwise()) {
	*     hole.points.reverse(); // Reverse for proper hole winding
	* }
	* ```
	* @returns `true` if the polygon's points are arranged clockwise, `false` if counter-clockwise
	*/
	isClockwise() {
		let area = 0;
		const points = this.points;
		const length = points.length;
		for (let i = 0; i < length; i += 2) {
			const x1 = points[i];
			const y1 = points[i + 1];
			const x2 = points[(i + 2) % length];
			const y2 = points[(i + 3) % length];
			area += (x2 - x1) * (y2 + y1);
		}
		return area < 0;
	}
	/**
	* Checks if this polygon completely contains another polygon.
	* Used for detecting holes in shapes, like when parsing SVG paths.
	* @example
	* ```ts
	* // Basic containment check
	* const outerSquare = new Polygon([0,0, 100,0, 100,100, 0,100]); // A square
	* const innerSquare = new Polygon([25,25, 75,25, 75,75, 25,75]); // A smaller square inside
	*
	* outerSquare.containsPolygon(innerSquare); // Returns true
	* innerSquare.containsPolygon(outerSquare); // Returns false
	* ```
	* @remarks
	* - Uses bounds check for quick rejection
	* - Tests all points for containment
	* @param polygon - The polygon to test for containment
	* @returns True if this polygon completely contains the other polygon
	* @see {@link Polygon.contains} For single point testing
	* @see {@link Polygon.getBounds} For bounds calculation
	*/
	containsPolygon(polygon) {
		const thisBounds = this.getBounds(tempRect$2);
		const otherBounds = polygon.getBounds(tempRect2);
		if (!thisBounds.containsRect(otherBounds)) return false;
		const points = polygon.points;
		for (let i = 0; i < points.length; i += 2) {
			const x = points[i];
			const y = points[i + 1];
			if (!this.contains(x, y)) return false;
		}
		return true;
	}
	/**
	* Creates a clone of this polygon.
	* @example
	* ```ts
	* // Basic cloning
	* const original = new Polygon([0, 0, 100, 0, 50, 100]);
	* const copy = original.clone();
	*
	* // Clone and modify
	* const modified = original.clone();
	* modified.points[0] = 10; // Modify first x coordinate
	* ```
	* @returns A copy of the polygon
	* @see {@link Polygon.copyFrom} For copying into existing polygon
	* @see {@link Polygon.copyTo} For copying to another polygon
	*/
	clone() {
		const points = this.points.slice();
		const polygon = new Polygon(points);
		polygon.closePath = this.closePath;
		return polygon;
	}
	/**
	* Checks whether the x and y coordinates passed to this function are contained within this polygon.
	* Uses raycasting algorithm for point-in-polygon testing.
	* @example
	* ```ts
	* // Basic containment check
	* const polygon = new Polygon([0, 0, 100, 0, 50, 100]);
	* const isInside = polygon.contains(25, 25); // true
	* ```
	* @param x - The X coordinate of the point to test
	* @param y - The Y coordinate of the point to test
	* @returns Whether the x/y coordinates are within this polygon
	* @see {@link Polygon.strokeContains} For checking stroke intersection
	* @see {@link Polygon.containsPolygon} For polygon-in-polygon testing
	*/
	contains(x, y) {
		let inside = false;
		const length = this.points.length / 2;
		for (let i = 0, j = length - 1; i < length; j = i++) {
			const xi = this.points[i * 2];
			const yi = this.points[i * 2 + 1];
			const xj = this.points[j * 2];
			const yj = this.points[j * 2 + 1];
			if (yi > y !== yj > y && x < (xj - xi) * ((y - yi) / (yj - yi)) + xi) inside = !inside;
		}
		return inside;
	}
	/**
	* Checks whether the x and y coordinates given are contained within this polygon including the stroke.
	* @example
	* ```ts
	* // Basic stroke check
	* const polygon = new Polygon([0, 0, 100, 0, 50, 100]);
	* const isOnStroke = polygon.strokeContains(25, 25, 4); // 4px line width
	*
	* // Check with different alignments
	* const innerStroke = polygon.strokeContains(25, 25, 4, 1);   // Inside
	* const centerStroke = polygon.strokeContains(25, 25, 4, 0.5); // Centered
	* const outerStroke = polygon.strokeContains(25, 25, 4, 0);   // Outside
	* ```
	* @param x - The X coordinate of the point to test
	* @param y - The Y coordinate of the point to test
	* @param strokeWidth - The width of the line to check
	* @param alignment - The alignment of the stroke (1 = inner, 0.5 = centered, 0 = outer)
	* @returns Whether the x/y coordinates are within this polygon's stroke
	* @see {@link Polygon.contains} For checking fill containment
	* @see {@link Polygon.getBounds} For getting stroke bounds
	*/
	strokeContains(x, y, strokeWidth, alignment = .5) {
		const { points } = this;
		const outerWidth = strokeWidth * (alignment === .5 ? alignment : (alignment - .5) * getOrientationOfPoints(points) + .5);
		const innerWidth = strokeWidth - outerWidth;
		const outerWidthSquared = outerWidth * outerWidth;
		const innerWidthSquared = innerWidth * innerWidth;
		const iterationLength = points.length - (this.closePath ? 0 : 2);
		for (let i = 0; i < iterationLength; i += 2) {
			const x1 = points[i];
			const y1 = points[i + 1];
			const x2 = points[(i + 2) % points.length];
			const y2 = points[(i + 3) % points.length];
			if (squaredDistanceToLineSegment(x, y, x1, y1, x2, y2) <= (Math.sign((x2 - x1) * (y - y1) - (y2 - y1) * (x - x1)) < 0 ? outerWidthSquared : innerWidthSquared)) return true;
		}
		return false;
	}
	/**
	* Returns the framing rectangle of the polygon as a Rectangle object.
	* @example
	* ```ts
	* // Basic bounds calculation
	* const polygon = new Polygon([0, 0, 100, 0, 50, 100]);
	* const bounds = polygon.getBounds();
	* // bounds: x=0, y=0, width=100, height=100
	*
	* // Reuse existing rectangle
	* const rect = new Rectangle();
	* polygon.getBounds(rect);
	* ```
	* @param out - Optional rectangle to store the result
	* @returns The framing rectangle
	* @see {@link Rectangle} For rectangle properties
	* @see {@link Polygon.contains} For checking if a point is inside
	*/
	getBounds(out) {
		out || (out = new Rectangle());
		const points = this.points;
		let minX = Infinity;
		let maxX = -Infinity;
		let minY = Infinity;
		let maxY = -Infinity;
		for (let i = 0, n = points.length; i < n; i += 2) {
			const x = points[i];
			const y = points[i + 1];
			minX = x < minX ? x : minX;
			maxX = x > maxX ? x : maxX;
			minY = y < minY ? y : minY;
			maxY = y > maxY ? y : maxY;
		}
		out.x = minX;
		out.width = maxX - minX;
		out.y = minY;
		out.height = maxY - minY;
		return out;
	}
	/**
	* Copies another polygon to this one.
	* @example
	* ```ts
	* // Basic copying
	* const source = new Polygon([0, 0, 100, 0, 50, 100]);
	* const target = new Polygon();
	* target.copyFrom(source);
	* ```
	* @param polygon - The polygon to copy from
	* @returns Returns itself
	* @see {@link Polygon.copyTo} For copying to another polygon
	* @see {@link Polygon.clone} For creating new polygon copy
	*/
	copyFrom(polygon) {
		this.points = polygon.points.slice();
		this.closePath = polygon.closePath;
		return this;
	}
	/**
	* Copies this polygon to another one.
	* @example
	* ```ts
	* // Basic copying
	* const source = new Polygon([0, 0, 100, 0, 50, 100]);
	* const target = new Polygon();
	* source.copyTo(target);
	* ```
	* @param polygon - The polygon to copy to
	* @returns Returns given parameter
	* @see {@link Polygon.copyFrom} For copying from another polygon
	* @see {@link Polygon.clone} For creating new polygon copy
	*/
	copyTo(polygon) {
		polygon.copyFrom(this);
		return polygon;
	}
	toString() {
		return `[pixi.js/math:PolygoncloseStroke=${this.closePath}points=${this.points.reduce((pointsDesc, currentPoint) => `${pointsDesc}, ${currentPoint}`, "")}]`;
	}
	/**
	* Get the last X coordinate of the polygon.
	* @example
	* ```ts
	* // Basic coordinate access
	* const polygon = new Polygon([0, 0, 100, 200, 300, 400]);
	* console.log(polygon.lastX); // 300
	* ```
	* @readonly
	* @returns The x-coordinate of the last vertex
	* @see {@link Polygon.lastY} For last Y coordinate
	* @see {@link Polygon.points} For raw points array
	*/
	get lastX() {
		return this.points[this.points.length - 2];
	}
	/**
	* Get the last Y coordinate of the polygon.
	* @example
	* ```ts
	* // Basic coordinate access
	* const polygon = new Polygon([0, 0, 100, 200, 300, 400]);
	* console.log(polygon.lastY); // 400
	* ```
	* @readonly
	* @returns The y-coordinate of the last vertex
	* @see {@link Polygon.lastX} For last X coordinate
	* @see {@link Polygon.points} For raw points array
	*/
	get lastY() {
		return this.points[this.points.length - 1];
	}
	/**
	* Get the last X coordinate of the polygon.
	* @readonly
	* @deprecated since 8.11.0, use {@link Polygon.lastX} instead.
	*/
	get x() {
		deprecation("8.11.0", "Polygon.lastX is deprecated, please use Polygon.lastX instead.");
		return this.points[this.points.length - 2];
	}
	/**
	* Get the last Y coordinate of the polygon.
	* @readonly
	* @deprecated since 8.11.0, use {@link Polygon.lastY} instead.
	*/
	get y() {
		deprecation("8.11.0", "Polygon.y is deprecated, please use Polygon.lastY instead.");
		return this.points[this.points.length - 1];
	}
	/**
	* Get the first X coordinate of the polygon.
	* @example
	* ```ts
	* // Basic coordinate access
	* const polygon = new Polygon([0, 0, 100, 200, 300, 400]);
	* console.log(polygon.x); // 0
	* ```
	* @readonly
	* @returns The x-coordinate of the first vertex
	* @see {@link Polygon.startY} For first Y coordinate
	* @see {@link Polygon.points} For raw points array
	*/
	get startX() {
		return this.points[0];
	}
	/**
	* Get the first Y coordinate of the polygon.
	* @example
	* ```ts
	* // Basic coordinate access
	* const polygon = new Polygon([0, 0, 100, 200, 300, 400]);
	* console.log(polygon.y); // 0
	* ```
	* @readonly
	* @returns The y-coordinate of the first vertex
	* @see {@link Polygon.startX} For first X coordinate
	* @see {@link Polygon.points} For raw points array
	*/
	get startY() {
		return this.points[1];
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/maths/shapes/RoundedRectangle.mjs
var isCornerWithinStroke = (pX, pY, cornerX, cornerY, radius, strokeWidthInner, strokeWidthOuter) => {
	const dx = pX - cornerX;
	const dy = pY - cornerY;
	const distance = Math.sqrt(dx * dx + dy * dy);
	return distance >= radius - strokeWidthInner && distance <= radius + strokeWidthOuter;
};
var RoundedRectangle = class RoundedRectangle {
	/**
	* @param x - The X coordinate of the upper-left corner of the rounded rectangle
	* @param y - The Y coordinate of the upper-left corner of the rounded rectangle
	* @param width - The overall width of this rounded rectangle
	* @param height - The overall height of this rounded rectangle
	* @param radius - Controls the radius of the rounded corners
	*/
	constructor(x = 0, y = 0, width = 0, height = 0, radius = 20) {
		/**
		* The type of the object, mainly used to avoid `instanceof` checks
		* @example
		* ```ts
		* // Check shape type
		* const shape = new RoundedRectangle(0, 0, 100, 100, 20);
		* console.log(shape.type); // 'roundedRectangle'
		*
		* // Use in type guards
		* if (shape.type === 'roundedRectangle') {
		*     console.log(shape.radius);
		* }
		* ```
		* @readonly
		* @default 'roundedRectangle'
		* @see {@link SHAPE_PRIMITIVE} For all shape types
		*/
		this.type = "roundedRectangle";
		this.x = x;
		this.y = y;
		this.width = width;
		this.height = height;
		this.radius = radius;
	}
	/**
	* Returns the framing rectangle of the rounded rectangle as a Rectangle object
	* @example
	* ```ts
	* // Basic bounds calculation
	* const rect = new RoundedRectangle(100, 100, 200, 150, 20);
	* const bounds = rect.getBounds();
	* // bounds: x=100, y=100, width=200, height=150
	*
	* // Reuse existing rectangle
	* const out = new Rectangle();
	* rect.getBounds(out);
	* ```
	* @remarks
	* - Rectangle matches outer dimensions
	* - Ignores corner radius
	* @param out - Optional rectangle to store the result
	* @returns The framing rectangle
	* @see {@link Rectangle} For rectangle properties
	* @see {@link RoundedRectangle.contains} For checking if a point is inside
	*/
	getBounds(out) {
		out || (out = new Rectangle());
		out.x = this.x;
		out.y = this.y;
		out.width = this.width;
		out.height = this.height;
		return out;
	}
	/**
	* Creates a clone of this Rounded Rectangle.
	* @example
	* ```ts
	* // Basic cloning
	* const original = new RoundedRectangle(100, 100, 200, 150, 20);
	* const copy = original.clone();
	*
	* // Clone and modify
	* const modified = original.clone();
	* modified.radius = 30;
	* modified.width *= 2;
	*
	* // Verify independence
	* console.log(original.radius);  // 20
	* console.log(modified.radius);  // 30
	* ```
	* @returns A copy of the rounded rectangle
	* @see {@link RoundedRectangle.copyFrom} For copying into existing rectangle
	* @see {@link RoundedRectangle.copyTo} For copying to another rectangle
	*/
	clone() {
		return new RoundedRectangle(this.x, this.y, this.width, this.height, this.radius);
	}
	/**
	* Copies another rectangle to this one.
	* @example
	* ```ts
	* // Basic copying
	* const source = new RoundedRectangle(100, 100, 200, 150, 20);
	* const target = new RoundedRectangle();
	* target.copyFrom(source);
	*
	* // Chain with other operations
	* const rect = new RoundedRectangle()
	*     .copyFrom(source)
	*     .getBounds(rect);
	* ```
	* @param rectangle - The rectangle to copy from
	* @returns Returns itself
	* @see {@link RoundedRectangle.copyTo} For copying to another rectangle
	* @see {@link RoundedRectangle.clone} For creating new rectangle copy
	*/
	copyFrom(rectangle) {
		this.x = rectangle.x;
		this.y = rectangle.y;
		this.width = rectangle.width;
		this.height = rectangle.height;
		this.radius = rectangle.radius;
		return this;
	}
	/**
	* Copies this rectangle to another one.
	* @example
	* ```ts
	* // Basic copying
	* const source = new RoundedRectangle(100, 100, 200, 150, 20);
	* const target = new RoundedRectangle();
	* source.copyTo(target);
	*
	* // Chain with other operations
	* const result = source
	*     .copyTo(new RoundedRectangle())
	*     .getBounds();
	* ```
	* @param rectangle - The rectangle to copy to
	* @returns Returns given parameter
	* @see {@link RoundedRectangle.copyFrom} For copying from another rectangle
	* @see {@link RoundedRectangle.clone} For creating new rectangle copy
	*/
	copyTo(rectangle) {
		rectangle.copyFrom(this);
		return rectangle;
	}
	/**
	* Checks whether the x and y coordinates given are contained within this Rounded Rectangle
	* @example
	* ```ts
	* // Basic containment check
	* const rect = new RoundedRectangle(100, 100, 200, 150, 20);
	* const isInside = rect.contains(150, 125); // true
	* // Check corner radius
	* const corner = rect.contains(100, 100); // false if within corner curve
	* ```
	* @remarks
	* - Returns false if width/height is 0 or negative
	* - Handles rounded corners with radius check
	* @param x - The X coordinate of the point to test
	* @param y - The Y coordinate of the point to test
	* @returns Whether the x/y coordinates are within this Rounded Rectangle
	* @see {@link RoundedRectangle.strokeContains} For checking stroke intersection
	* @see {@link RoundedRectangle.getBounds} For getting containing rectangle
	*/
	contains(x, y) {
		if (this.width <= 0 || this.height <= 0) return false;
		if (x >= this.x && x <= this.x + this.width) {
			if (y >= this.y && y <= this.y + this.height) {
				const radius = Math.max(0, Math.min(this.radius, Math.min(this.width, this.height) / 2));
				if (y >= this.y + radius && y <= this.y + this.height - radius || x >= this.x + radius && x <= this.x + this.width - radius) return true;
				let dx = x - (this.x + radius);
				let dy = y - (this.y + radius);
				const radius2 = radius * radius;
				if (dx * dx + dy * dy <= radius2) return true;
				dx = x - (this.x + this.width - radius);
				if (dx * dx + dy * dy <= radius2) return true;
				dy = y - (this.y + this.height - radius);
				if (dx * dx + dy * dy <= radius2) return true;
				dx = x - (this.x + radius);
				if (dx * dx + dy * dy <= radius2) return true;
			}
		}
		return false;
	}
	/**
	* Checks whether the x and y coordinates given are contained within this rectangle including the stroke.
	* @example
	* ```ts
	* // Basic stroke check
	* const rect = new RoundedRectangle(100, 100, 200, 150, 20);
	* const isOnStroke = rect.strokeContains(150, 100, 4); // 4px line width
	*
	* // Check with different alignments
	* const innerStroke = rect.strokeContains(150, 100, 4, 1);   // Inside
	* const centerStroke = rect.strokeContains(150, 100, 4, 0.5); // Centered
	* const outerStroke = rect.strokeContains(150, 100, 4, 0);   // Outside
	* ```
	* @param pX - The X coordinate of the point to test
	* @param pY - The Y coordinate of the point to test
	* @param strokeWidth - The width of the line to check
	* @param alignment - The alignment of the stroke (1 = inner, 0.5 = centered, 0 = outer)
	* @returns Whether the x/y coordinates are within this rectangle's stroke
	* @see {@link RoundedRectangle.contains} For checking fill containment
	* @see {@link RoundedRectangle.getBounds} For getting stroke bounds
	*/
	strokeContains(pX, pY, strokeWidth, alignment = .5) {
		const { x, y, width, height } = this;
		const radius = Math.max(0, Math.min(this.radius, Math.min(width, height) / 2));
		const strokeWidthOuter = strokeWidth * (1 - alignment);
		const strokeWidthInner = strokeWidth - strokeWidthOuter;
		const innerX = x + radius;
		const innerY = y + radius;
		const innerWidth = width - radius * 2;
		const innerHeight = height - radius * 2;
		const rightBound = x + width;
		const bottomBound = y + height;
		if ((pX >= x - strokeWidthOuter && pX <= x + strokeWidthInner || pX >= rightBound - strokeWidthInner && pX <= rightBound + strokeWidthOuter) && pY >= innerY && pY <= innerY + innerHeight) return true;
		if ((pY >= y - strokeWidthOuter && pY <= y + strokeWidthInner || pY >= bottomBound - strokeWidthInner && pY <= bottomBound + strokeWidthOuter) && pX >= innerX && pX <= innerX + innerWidth) return true;
		return pX < innerX && pY < innerY && isCornerWithinStroke(pX, pY, innerX, innerY, radius, strokeWidthInner, strokeWidthOuter) || pX > rightBound - radius && pY < innerY && isCornerWithinStroke(pX, pY, rightBound - radius, innerY, radius, strokeWidthInner, strokeWidthOuter) || pX > rightBound - radius && pY > bottomBound - radius && isCornerWithinStroke(pX, pY, rightBound - radius, bottomBound - radius, radius, strokeWidthInner, strokeWidthOuter) || pX < innerX && pY > bottomBound - radius && isCornerWithinStroke(pX, pY, innerX, bottomBound - radius, radius, strokeWidthInner, strokeWidthOuter);
	}
	toString() {
		return `[pixi.js/math:RoundedRectangle x=${this.x} y=${this.y}width=${this.width} height=${this.height} radius=${this.radius}]`;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/AbstractGraphicsContextSystem.mjs
var AbstractGraphicsContextRenderData = class {
	constructor() {
		this.instructions = new InstructionSet();
	}
	init(options) {
		const maxTextures = options.maxTextures;
		this.batcher ? this.batcher._updateMaxTextures(maxTextures) : this.batcher = this._createBatcher(maxTextures);
		this.instructions.reset();
	}
	destroy() {
		this.batcher.destroy();
		this.instructions.destroy();
		this.batcher = null;
		this.instructions = null;
	}
};
var AbstractGpuGraphicsContext = class {
	constructor() {
		this.batches = [];
	}
	reset() {
		if (this.batches) this.batches.forEach((batch) => {
			BigPool.return(batch);
		});
		if (this.graphicsData) BigPool.return(this.graphicsData);
		this.isBatchable = false;
		this.context = null;
		this.batches.length = 0;
		this.graphicsData = null;
	}
	destroy() {
		this.reset();
		this.batches = null;
	}
};
var AbstractGraphicsContextSystem = class {
	/**
	* @param renderer - The renderer this system works for
	* @param name - Name of the managed contexts, for the garbage collector
	*/
	constructor(renderer, name) {
		this._renderer = renderer;
		this._managedContexts = new GCManagedHash({
			renderer,
			type: "resource",
			name
		});
	}
	/**
	* Returns the render data for a given GraphicsContext.
	* @param context - The GraphicsContext to get the render data for.
	* @internal
	*/
	getContextRenderData(context) {
		return this._getGpuData(context).graphicsData || this._initContextRenderData(context);
	}
	/**
	* Updates the GPU context for a given GraphicsContext.
	* If the context is dirty, it will rebuild the batches and geometry data.
	* @param context - The GraphicsContext to update.
	* @returns The updated GPU context.
	* @internal
	*/
	updateGpuContext(context) {
		const hasContext = !!this._getGpuData(context);
		const gpuContext = this._getGpuData(context) || this._initContext(context);
		if (context.dirty || !hasContext) {
			if (hasContext) {
				gpuContext.reset();
				gpuContext.context = context;
			}
			this._buildContextData(context, gpuContext);
			const batchMode = context.batchMode;
			if (context.customShader || batchMode === "no-batch") gpuContext.isBatchable = false;
			else if (batchMode === "auto") gpuContext.isBatchable = this._getGeometrySize(gpuContext).attributes < 400;
			else gpuContext.isBatchable = true;
			context.dirty = false;
		}
		return gpuContext;
	}
	/**
	* Returns the GPU context for a given GraphicsContext.
	* If it does not exist, it will initialize a new one.
	* @param context - The GraphicsContext to get the GPU context for.
	* @returns The GPU context for the given GraphicsContext.
	* @internal
	*/
	getGpuContext(context) {
		return this._getGpuData(context) || this._initContext(context);
	}
	_getGpuData(context) {
		return context._gpuData[this._renderer.uid];
	}
	_initContextRenderData(context) {
		const maxTextures = this._renderer.limits.maxBatchableTextures;
		const gpuContext = this._getGpuData(context);
		const graphicsData = this._getRenderData(maxTextures, gpuContext);
		const { batches } = gpuContext;
		gpuContext.graphicsData = graphicsData;
		const { attributes, indices } = this._getGeometrySize(gpuContext);
		for (let i = 0; i < batches.length; i++) batches[i].applyTransform = false;
		const batcher = graphicsData.batcher;
		batcher.ensureAttributeBuffer(attributes);
		batcher.ensureIndexBuffer(indices);
		batcher.begin();
		for (let i = 0; i < batches.length; i++) batcher.add(batches[i]);
		batcher.finish(graphicsData.instructions);
		const geometry = batcher.geometry;
		geometry.indexBuffer.setDataWithSize(batcher.indexBuffer, batcher.indexSize, true);
		geometry.buffers[0].setDataWithSize(batcher.attributeBuffer.float32View, batcher.attributeSize, true);
		const drawBatches = batcher.batches;
		for (let i = 0; i < batcher.batchIndex; i++) {
			const batch = drawBatches[i];
			batch.bindGroup = getTextureBatchBindGroup(batch.textures.textures, batch.textures.count, maxTextures);
		}
		return graphicsData;
	}
	_initContext(context) {
		const gpuContext = this._createGpuContext();
		gpuContext.context = context;
		context._gpuData[this._renderer.uid] = gpuContext;
		this._managedContexts.add(context);
		return gpuContext;
	}
	destroy() {
		this._managedContexts.destroy();
		this._renderer = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/shared/geometry/utils/buildUvs.mjs
function buildUvs(vertices, verticesStride, verticesOffset, uvs, uvsOffset, uvsStride, size, matrix = null) {
	let index = 0;
	verticesOffset *= verticesStride;
	uvsOffset *= uvsStride;
	const a = matrix.a;
	const b = matrix.b;
	const c = matrix.c;
	const d = matrix.d;
	const tx = matrix.tx;
	const ty = matrix.ty;
	while (index < size) {
		const x = vertices[verticesOffset];
		const y = vertices[verticesOffset + 1];
		uvs[uvsOffset] = a * x + c * y + tx;
		uvs[uvsOffset + 1] = b * x + d * y + ty;
		uvsOffset += uvsStride;
		verticesOffset += verticesStride;
		index++;
	}
}
function buildSimpleUvs(uvs, uvsOffset, uvsStride, size) {
	let index = 0;
	uvsOffset *= uvsStride;
	while (index < size) {
		uvs[uvsOffset] = 0;
		uvs[uvsOffset + 1] = 0;
		uvsOffset += uvsStride;
		index++;
	}
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/shared/geometry/utils/transformVertices.mjs
function transformVertices(vertices, m, offset, stride, size) {
	const a = m.a;
	const b = m.b;
	const c = m.c;
	const d = m.d;
	const tx = m.tx;
	const ty = m.ty;
	offset || (offset = 0);
	stride || (stride = 2);
	size || (size = vertices.length / stride - offset);
	let index = offset * stride;
	for (let i = 0; i < size; i++) {
		const x = vertices[index];
		const y = vertices[index + 1];
		vertices[index] = a * x + c * y + tx;
		vertices[index + 1] = b * x + d * y + ty;
		index += stride;
	}
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/AbstractBatchableGraphics.mjs
var identityMatrix = new Matrix();
var AbstractBatchableGraphics = class {
	constructor() {
		this.packAsQuad = false;
		this.topology = "triangle-list";
		this.applyTransform = true;
		this.roundPixels = 0;
		this._batcher = null;
		this._batch = null;
	}
	get blendMode() {
		if (this.renderable && this.applyTransform) return this.renderable.groupBlendMode;
		return "normal";
	}
	get color() {
		const rgb = this.baseColor;
		const bgr = rgb >> 16 | rgb & 65280 | (rgb & 255) << 16;
		const renderable = this.renderable;
		if (renderable) return multiplyHexColors(bgr, renderable.groupColor) + (this.alpha * renderable.groupAlpha * 255 << 24);
		return bgr + (this.alpha * 255 << 24);
	}
	get transform() {
		return this.renderable?.groupTransform || identityMatrix;
	}
	reset() {
		this.applyTransform = true;
		this.renderable = null;
		this.topology = "triangle-list";
	}
	destroy() {
		this.renderable = null;
		this.texture = null;
		this._batcher = null;
		this._batch = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/BatchableGraphics.mjs
var BatchableGraphics = class extends AbstractBatchableGraphics {
	constructor() {
		super(...arguments);
		this.batcherName = "default";
	}
	get uvs() {
		return this.geometryData.uvs;
	}
	get positions() {
		return this.geometryData.vertices;
	}
	get indices() {
		return this.geometryData.indices;
	}
	copyTo(gpuBuffer) {
		gpuBuffer.indexOffset = this.indexOffset;
		gpuBuffer.indexSize = this.indexSize;
		gpuBuffer.attributeOffset = this.attributeOffset;
		gpuBuffer.attributeSize = this.attributeSize;
		gpuBuffer.baseColor = this.baseColor;
		gpuBuffer.alpha = this.alpha;
		gpuBuffer.texture = this.texture;
		gpuBuffer.geometryData = this.geometryData;
		gpuBuffer.topology = this.topology;
	}
	destroy() {
		super.destroy();
		this.geometryData = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildCircle.mjs
var buildCircle = {
	extension: {
		type: ExtensionType.ShapeBuilder,
		name: "circle"
	},
	build(shape, points) {
		let x;
		let y;
		let dx;
		let dy;
		let rx;
		let ry;
		if (shape.type === "circle") {
			const circle = shape;
			rx = ry = circle.radius;
			if (rx <= 0) return false;
			x = circle.x;
			y = circle.y;
			dx = dy = 0;
		} else if (shape.type === "ellipse") {
			const ellipse = shape;
			rx = ellipse.halfWidth;
			ry = ellipse.halfHeight;
			if (rx <= 0 || ry <= 0) return false;
			x = ellipse.x;
			y = ellipse.y;
			dx = dy = 0;
		} else {
			const roundedRect = shape;
			const halfWidth = roundedRect.width / 2;
			const halfHeight = roundedRect.height / 2;
			x = roundedRect.x + halfWidth;
			y = roundedRect.y + halfHeight;
			rx = ry = Math.max(0, Math.min(roundedRect.radius, Math.min(halfWidth, halfHeight)));
			dx = halfWidth - rx;
			dy = halfHeight - ry;
		}
		if (dx < 0 || dy < 0) return false;
		const n = Math.ceil(2.3 * Math.sqrt(rx + ry));
		const m = n * 8 + (dx ? 4 : 0) + (dy ? 4 : 0);
		if (m === 0) return false;
		if (n === 0) {
			points[0] = points[6] = x + dx;
			points[1] = points[3] = y + dy;
			points[2] = points[4] = x - dx;
			points[5] = points[7] = y - dy;
			return true;
		}
		let j1 = 0;
		let j2 = n * 4 + (dx ? 2 : 0) + 2;
		let j3 = j2;
		let j4 = m;
		let x0 = dx + rx;
		let y0 = dy;
		let x1 = x + x0;
		let x2 = x - x0;
		let y1 = y + y0;
		points[j1++] = x1;
		points[j1++] = y1;
		points[--j2] = y1;
		points[--j2] = x2;
		if (dy) {
			const y22 = y - y0;
			points[j3++] = x2;
			points[j3++] = y22;
			points[--j4] = y22;
			points[--j4] = x1;
		}
		for (let i = 1; i < n; i++) {
			const a = Math.PI / 2 * (i / n);
			const x02 = dx + Math.cos(a) * rx;
			const y02 = dy + Math.sin(a) * ry;
			const x12 = x + x02;
			const x22 = x - x02;
			const y12 = y + y02;
			const y22 = y - y02;
			points[j1++] = x12;
			points[j1++] = y12;
			points[--j2] = y12;
			points[--j2] = x22;
			points[j3++] = x22;
			points[j3++] = y22;
			points[--j4] = y22;
			points[--j4] = x12;
		}
		x0 = dx;
		y0 = dy + ry;
		x1 = x + x0;
		x2 = x - x0;
		y1 = y + y0;
		const y2 = y - y0;
		points[j1++] = x1;
		points[j1++] = y1;
		points[--j4] = y2;
		points[--j4] = x1;
		if (dx) {
			points[j1++] = x2;
			points[j1++] = y1;
			points[--j4] = y2;
			points[--j4] = x2;
		}
		return true;
	},
	triangulate(points, vertices, verticesStride, verticesOffset, indices, indicesOffset) {
		if (points.length === 0) return;
		let centerX = 0;
		let centerY = 0;
		for (let i = 0; i < points.length; i += 2) {
			centerX += points[i];
			centerY += points[i + 1];
		}
		centerX /= points.length / 2;
		centerY /= points.length / 2;
		let count = verticesOffset;
		vertices[count * verticesStride] = centerX;
		vertices[count * verticesStride + 1] = centerY;
		const centerIndex = count++;
		for (let i = 0; i < points.length; i += 2) {
			vertices[count * verticesStride] = points[i];
			vertices[count * verticesStride + 1] = points[i + 1];
			if (i > 0) {
				indices[indicesOffset++] = count;
				indices[indicesOffset++] = centerIndex;
				indices[indicesOffset++] = count - 1;
			}
			count++;
		}
		indices[indicesOffset++] = centerIndex + 1;
		indices[indicesOffset++] = centerIndex;
		indices[indicesOffset++] = count - 1;
	}
};
var buildEllipse = {
	...buildCircle,
	extension: {
		...buildCircle.extension,
		name: "ellipse"
	}
};
var buildRoundedRectangle = {
	...buildCircle,
	extension: {
		...buildCircle.extension,
		name: "roundedRectangle"
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/const.mjs
var closePointEps = 1e-4;
var curveEps = 1e-4;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildLine.mjs
function square(x, y, nx, ny, innerWeight, outerWeight, clockwise, verts) {
	const ix = x - nx * innerWeight;
	const iy = y - ny * innerWeight;
	const ox = x + nx * outerWeight;
	const oy = y + ny * outerWeight;
	let exx;
	let eyy;
	if (clockwise) {
		exx = ny;
		eyy = -nx;
	} else {
		exx = -ny;
		eyy = nx;
	}
	const eix = ix + exx;
	const eiy = iy + eyy;
	const eox = ox + exx;
	const eoy = oy + eyy;
	verts.push(eix, eiy);
	verts.push(eox, eoy);
	return 2;
}
function round(cx, cy, sx, sy, ex, ey, verts, clockwise) {
	const cx2p0x = sx - cx;
	const cy2p0y = sy - cy;
	let angle0 = Math.atan2(cx2p0x, cy2p0y);
	let angle1 = Math.atan2(ex - cx, ey - cy);
	if (clockwise && angle0 < angle1) angle0 += Math.PI * 2;
	else if (!clockwise && angle0 > angle1) angle1 += Math.PI * 2;
	let startAngle = angle0;
	const angleDiff = angle1 - angle0;
	const absAngleDiff = Math.abs(angleDiff);
	const radius = Math.sqrt(cx2p0x * cx2p0x + cy2p0y * cy2p0y);
	const segCount = (15 * absAngleDiff * Math.sqrt(radius) / Math.PI >> 0) + 1;
	const angleInc = angleDiff / segCount;
	startAngle += angleInc;
	if (clockwise) {
		verts.push(cx, cy);
		verts.push(sx, sy);
		for (let i = 1, angle = startAngle; i < segCount; i++, angle += angleInc) {
			verts.push(cx, cy);
			verts.push(cx + Math.sin(angle) * radius, cy + Math.cos(angle) * radius);
		}
		verts.push(cx, cy);
		verts.push(ex, ey);
	} else {
		verts.push(sx, sy);
		verts.push(cx, cy);
		for (let i = 1, angle = startAngle; i < segCount; i++, angle += angleInc) {
			verts.push(cx + Math.sin(angle) * radius, cy + Math.cos(angle) * radius);
			verts.push(cx, cy);
		}
		verts.push(ex, ey);
		verts.push(cx, cy);
	}
	return segCount * 2;
}
function buildLine(points, lineStyle, flipAlignment, closed, vertices, indices) {
	const eps = closePointEps;
	if (points.length === 0) return;
	const style = lineStyle;
	let alignment = style.alignment;
	if (lineStyle.alignment !== .5) {
		let orientation = getOrientationOfPoints(points);
		if (flipAlignment) orientation *= -1;
		alignment = (alignment - .5) * orientation + .5;
	}
	const firstPoint = new Point(points[0], points[1]);
	const lastPoint = new Point(points[points.length - 2], points[points.length - 1]);
	const closedShape = closed;
	const closedPath = Math.abs(firstPoint.x - lastPoint.x) < eps && Math.abs(firstPoint.y - lastPoint.y) < eps;
	if (closedShape) {
		points = points.slice();
		if (closedPath) {
			points.pop();
			points.pop();
			lastPoint.set(points[points.length - 2], points[points.length - 1]);
		}
		const midPointX = (firstPoint.x + lastPoint.x) * .5;
		const midPointY = (lastPoint.y + firstPoint.y) * .5;
		points.unshift(midPointX, midPointY);
		points.push(midPointX, midPointY);
	}
	const verts = vertices;
	const length = points.length / 2;
	let indexCount = points.length;
	const indexStart = verts.length / 2;
	const width = style.width / 2;
	const widthSquared = width * width;
	const miterLimitSquared = style.miterLimit * style.miterLimit;
	let x0 = points[0];
	let y0 = points[1];
	let x1 = points[2];
	let y1 = points[3];
	let x2 = 0;
	let y2 = 0;
	let perpX = -(y0 - y1);
	let perpY = x0 - x1;
	let perp1x = 0;
	let perp1y = 0;
	let dist = Math.sqrt(perpX * perpX + perpY * perpY);
	perpX /= dist;
	perpY /= dist;
	perpX *= width;
	perpY *= width;
	const ratio = alignment;
	const innerWeight = (1 - ratio) * 2;
	const outerWeight = ratio * 2;
	if (!closedShape) {
		if (style.cap === "round") indexCount += round(x0 - perpX * (innerWeight - outerWeight) * .5, y0 - perpY * (innerWeight - outerWeight) * .5, x0 - perpX * innerWeight, y0 - perpY * innerWeight, x0 + perpX * outerWeight, y0 + perpY * outerWeight, verts, true) + 2;
		else if (style.cap === "square") indexCount += square(x0, y0, perpX, perpY, innerWeight, outerWeight, true, verts);
	}
	verts.push(x0 - perpX * innerWeight, y0 - perpY * innerWeight);
	verts.push(x0 + perpX * outerWeight, y0 + perpY * outerWeight);
	for (let i = 1; i < length - 1; ++i) {
		x0 = points[(i - 1) * 2];
		y0 = points[(i - 1) * 2 + 1];
		x1 = points[i * 2];
		y1 = points[i * 2 + 1];
		x2 = points[(i + 1) * 2];
		y2 = points[(i + 1) * 2 + 1];
		perpX = -(y0 - y1);
		perpY = x0 - x1;
		dist = Math.sqrt(perpX * perpX + perpY * perpY);
		perpX /= dist;
		perpY /= dist;
		perpX *= width;
		perpY *= width;
		perp1x = -(y1 - y2);
		perp1y = x1 - x2;
		dist = Math.sqrt(perp1x * perp1x + perp1y * perp1y);
		perp1x /= dist;
		perp1y /= dist;
		perp1x *= width;
		perp1y *= width;
		const dx0 = x1 - x0;
		const dy0 = y0 - y1;
		const dx1 = x1 - x2;
		const dy1 = y2 - y1;
		const dot = dx0 * dx1 + dy0 * dy1;
		const cross = dy0 * dx1 - dy1 * dx0;
		const clockwise = cross < 0;
		if (Math.abs(cross) < .001 * Math.abs(dot)) {
			verts.push(x1 - perpX * innerWeight, y1 - perpY * innerWeight);
			verts.push(x1 + perpX * outerWeight, y1 + perpY * outerWeight);
			if (dot >= 0) {
				if (style.join === "round") indexCount += round(x1, y1, x1 - perpX * innerWeight, y1 - perpY * innerWeight, x1 - perp1x * innerWeight, y1 - perp1y * innerWeight, verts, false) + 4;
				else indexCount += 2;
				verts.push(x1 - perp1x * outerWeight, y1 - perp1y * outerWeight);
				verts.push(x1 + perp1x * innerWeight, y1 + perp1y * innerWeight);
			}
			continue;
		}
		const c1 = (-perpX + x0) * (-perpY + y1) - (-perpX + x1) * (-perpY + y0);
		const c2 = (-perp1x + x2) * (-perp1y + y1) - (-perp1x + x1) * (-perp1y + y2);
		const px = (dx0 * c2 - dx1 * c1) / cross;
		const py = (dy1 * c1 - dy0 * c2) / cross;
		const pDist = (px - x1) * (px - x1) + (py - y1) * (py - y1);
		const imx = x1 + (px - x1) * innerWeight;
		const imy = y1 + (py - y1) * innerWeight;
		const omx = x1 - (px - x1) * outerWeight;
		const omy = y1 - (py - y1) * outerWeight;
		const smallerInsideSegmentSq = Math.min(dx0 * dx0 + dy0 * dy0, dx1 * dx1 + dy1 * dy1);
		const insideWeight = clockwise ? innerWeight : outerWeight;
		if (pDist <= smallerInsideSegmentSq + insideWeight * insideWeight * widthSquared) {
			if (style.join === "bevel" || pDist / widthSquared > miterLimitSquared) {
				if (clockwise) {
					verts.push(imx, imy);
					verts.push(x1 + perpX * outerWeight, y1 + perpY * outerWeight);
					verts.push(imx, imy);
					verts.push(x1 + perp1x * outerWeight, y1 + perp1y * outerWeight);
				} else {
					verts.push(x1 - perpX * innerWeight, y1 - perpY * innerWeight);
					verts.push(omx, omy);
					verts.push(x1 - perp1x * innerWeight, y1 - perp1y * innerWeight);
					verts.push(omx, omy);
				}
				indexCount += 2;
			} else if (style.join === "round") {
				if (clockwise) {
					verts.push(imx, imy);
					verts.push(x1 + perpX * outerWeight, y1 + perpY * outerWeight);
					indexCount += round(x1, y1, x1 + perpX * outerWeight, y1 + perpY * outerWeight, x1 + perp1x * outerWeight, y1 + perp1y * outerWeight, verts, true) + 4;
					verts.push(imx, imy);
					verts.push(x1 + perp1x * outerWeight, y1 + perp1y * outerWeight);
				} else {
					verts.push(x1 - perpX * innerWeight, y1 - perpY * innerWeight);
					verts.push(omx, omy);
					indexCount += round(x1, y1, x1 - perpX * innerWeight, y1 - perpY * innerWeight, x1 - perp1x * innerWeight, y1 - perp1y * innerWeight, verts, false) + 4;
					verts.push(x1 - perp1x * innerWeight, y1 - perp1y * innerWeight);
					verts.push(omx, omy);
				}
			} else {
				verts.push(imx, imy);
				verts.push(omx, omy);
			}
		} else {
			verts.push(x1 - perpX * innerWeight, y1 - perpY * innerWeight);
			verts.push(x1 + perpX * outerWeight, y1 + perpY * outerWeight);
			if (style.join === "round") {
				if (clockwise) indexCount += round(x1, y1, x1 + perpX * outerWeight, y1 + perpY * outerWeight, x1 + perp1x * outerWeight, y1 + perp1y * outerWeight, verts, true) + 2;
				else indexCount += round(x1, y1, x1 - perpX * innerWeight, y1 - perpY * innerWeight, x1 - perp1x * innerWeight, y1 - perp1y * innerWeight, verts, false) + 2;
			} else if (style.join === "miter" && pDist / widthSquared <= miterLimitSquared) {
				if (clockwise) {
					verts.push(omx, omy);
					verts.push(omx, omy);
				} else {
					verts.push(imx, imy);
					verts.push(imx, imy);
				}
				indexCount += 2;
			}
			verts.push(x1 - perp1x * innerWeight, y1 - perp1y * innerWeight);
			verts.push(x1 + perp1x * outerWeight, y1 + perp1y * outerWeight);
			indexCount += 2;
		}
	}
	x0 = points[(length - 2) * 2];
	y0 = points[(length - 2) * 2 + 1];
	x1 = points[(length - 1) * 2];
	y1 = points[(length - 1) * 2 + 1];
	perpX = -(y0 - y1);
	perpY = x0 - x1;
	dist = Math.sqrt(perpX * perpX + perpY * perpY);
	perpX /= dist;
	perpY /= dist;
	perpX *= width;
	perpY *= width;
	verts.push(x1 - perpX * innerWeight, y1 - perpY * innerWeight);
	verts.push(x1 + perpX * outerWeight, y1 + perpY * outerWeight);
	if (!closedShape) {
		if (style.cap === "round") indexCount += round(x1 - perpX * (innerWeight - outerWeight) * .5, y1 - perpY * (innerWeight - outerWeight) * .5, x1 - perpX * innerWeight, y1 - perpY * innerWeight, x1 + perpX * outerWeight, y1 + perpY * outerWeight, verts, false) + 2;
		else if (style.cap === "square") indexCount += square(x1, y1, perpX, perpY, innerWeight, outerWeight, false, verts);
	}
	const eps2 = curveEps * curveEps;
	for (let i = indexStart; i < indexCount + indexStart - 2; ++i) {
		x0 = verts[i * 2];
		y0 = verts[i * 2 + 1];
		x1 = verts[(i + 1) * 2];
		y1 = verts[(i + 1) * 2 + 1];
		x2 = verts[(i + 2) * 2];
		y2 = verts[(i + 2) * 2 + 1];
		if (Math.abs(x0 * (y1 - y2) + x1 * (y2 - y0) + x2 * (y0 - y1)) < eps2) continue;
		indices.push(i, i + 1, i + 2);
	}
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildPixelLine.mjs
function buildPixelLine(points, closed, vertices, indices) {
	const eps = closePointEps;
	if (points.length === 0) return;
	const fx = points[0];
	const fy = points[1];
	const lx = points[points.length - 2];
	const ly = points[points.length - 1];
	const closePath = closed || Math.abs(fx - lx) < eps && Math.abs(fy - ly) < eps;
	const verts = vertices;
	const length = points.length / 2;
	const indexStart = verts.length / 2;
	for (let i = 0; i < length; i++) {
		verts.push(points[i * 2]);
		verts.push(points[i * 2 + 1]);
	}
	for (let i = 0; i < length - 1; i++) indices.push(indexStart + i, indexStart + i + 1);
	if (closePath) indices.push(indexStart + length - 1, indexStart);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/utils/triangulateWithHoles.mjs
function triangulateWithHoles(points, holes, vertices, verticesStride, verticesOffset, indices, indicesOffset) {
	const triangles = earcut(points, holes, 2);
	if (!triangles) return;
	for (let i = 0; i < triangles.length; i += 3) {
		indices[indicesOffset++] = triangles[i] + verticesOffset;
		indices[indicesOffset++] = triangles[i + 1] + verticesOffset;
		indices[indicesOffset++] = triangles[i + 2] + verticesOffset;
	}
	let index = verticesOffset * verticesStride;
	for (let i = 0; i < points.length; i += 2) {
		vertices[index] = points[i];
		vertices[index + 1] = points[i + 1];
		index += verticesStride;
	}
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildPolygon.mjs
var emptyArray = [];
var buildPolygon = {
	extension: {
		type: ExtensionType.ShapeBuilder,
		name: "polygon"
	},
	build(shape, points) {
		for (let i = 0; i < shape.points.length; i++) points[i] = shape.points[i];
		return true;
	},
	triangulate(points, vertices, verticesStride, verticesOffset, indices, indicesOffset) {
		triangulateWithHoles(points, emptyArray, vertices, verticesStride, verticesOffset, indices, indicesOffset);
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildRectangle.mjs
var buildRectangle = {
	extension: {
		type: ExtensionType.ShapeBuilder,
		name: "rectangle"
	},
	build(shape, points) {
		const rectData = shape;
		const x = rectData.x;
		const y = rectData.y;
		const width = rectData.width;
		const height = rectData.height;
		if (!(width > 0 && height > 0)) return false;
		points[0] = x;
		points[1] = y;
		points[2] = x + width;
		points[3] = y;
		points[4] = x + width;
		points[5] = y + height;
		points[6] = x;
		points[7] = y + height;
		return true;
	},
	triangulate(points, vertices, verticesStride, verticesOffset, indices, indicesOffset) {
		let count = 0;
		verticesOffset *= verticesStride;
		vertices[verticesOffset + count] = points[0];
		vertices[verticesOffset + count + 1] = points[1];
		count += verticesStride;
		vertices[verticesOffset + count] = points[2];
		vertices[verticesOffset + count + 1] = points[3];
		count += verticesStride;
		vertices[verticesOffset + count] = points[6];
		vertices[verticesOffset + count + 1] = points[7];
		count += verticesStride;
		vertices[verticesOffset + count] = points[4];
		vertices[verticesOffset + count + 1] = points[5];
		count += verticesStride;
		const verticesIndex = verticesOffset / verticesStride;
		indices[indicesOffset++] = verticesIndex;
		indices[indicesOffset++] = verticesIndex + 1;
		indices[indicesOffset++] = verticesIndex + 2;
		indices[indicesOffset++] = verticesIndex + 1;
		indices[indicesOffset++] = verticesIndex + 3;
		indices[indicesOffset++] = verticesIndex + 2;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildTriangle.mjs
var buildTriangle = {
	extension: {
		type: ExtensionType.ShapeBuilder,
		name: "triangle"
	},
	build(shape, points) {
		points[0] = shape.x;
		points[1] = shape.y;
		points[2] = shape.x2;
		points[3] = shape.y2;
		points[4] = shape.x3;
		points[5] = shape.y3;
		return true;
	},
	triangulate(points, vertices, verticesStride, verticesOffset, indices, indicesOffset) {
		let count = 0;
		verticesOffset *= verticesStride;
		vertices[verticesOffset + count] = points[0];
		vertices[verticesOffset + count + 1] = points[1];
		count += verticesStride;
		vertices[verticesOffset + count] = points[2];
		vertices[verticesOffset + count + 1] = points[3];
		count += verticesStride;
		vertices[verticesOffset + count] = points[4];
		vertices[verticesOffset + count + 1] = points[5];
		const verticesIndex = verticesOffset / verticesStride;
		indices[indicesOffset++] = verticesIndex;
		indices[indicesOffset++] = verticesIndex + 1;
		indices[indicesOffset++] = verticesIndex + 2;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/fill/FillGradient.mjs
var emptyColorStops = [{
	offset: 0,
	color: "white"
}, {
	offset: 1,
	color: "black"
}];
var _FillGradient = class _FillGradient {
	constructor(...args) {
		/**
		* Unique identifier for this gradient instance
		* @internal
		*/
		this.uid = uid("fillGradient");
		/**
		* Internal tick counter to track changes in the gradient.
		* This is used to invalidate the gradient when the texture changes.
		* @internal
		*/
		this._tick = 0;
		/** Type of gradient - currently only supports 'linear' */
		this.type = "linear";
		/** Array of color stops defining the gradient */
		this.colorStops = [];
		let options = ensureGradientOptions(args);
		options = {
			...options.type === "radial" ? _FillGradient.defaultRadialOptions : _FillGradient.defaultLinearOptions,
			...definedProps(options)
		};
		this._textureSize = options.textureSize;
		this._wrapMode = options.wrapMode;
		if (options.type === "radial") {
			this.center = options.center;
			this.outerCenter = options.outerCenter ?? this.center;
			this.innerRadius = options.innerRadius;
			this.outerRadius = options.outerRadius;
			this.scale = options.scale;
			this.rotation = options.rotation;
		} else {
			this.start = options.start;
			this.end = options.end;
		}
		this.textureSpace = options.textureSpace;
		this.type = options.type;
		options.colorStops.forEach((stop) => {
			this.addColorStop(stop.offset, stop.color);
		});
	}
	/**
	* Adds a color stop to the gradient
	* @param offset - Position of the stop (0-1)
	* @param color - Color of the stop
	* @returns This gradient instance for chaining
	*/
	addColorStop(offset, color) {
		this.colorStops.push({
			offset,
			color: Color.shared.setValue(color).toHexa()
		});
		return this;
	}
	/**
	* Builds the internal texture and transform for the gradient.
	* Called automatically when the gradient is first used.
	* @internal
	*/
	buildLinearGradient() {
		if (this.texture) return;
		let { x: x0, y: y0 } = this.start;
		let { x: x1, y: y1 } = this.end;
		let dx = x1 - x0;
		let dy = y1 - y0;
		const flip = dx < 0 || dy < 0;
		if (this._wrapMode === "clamp-to-edge") {
			if (dx < 0) {
				const temp = x0;
				x0 = x1;
				x1 = temp;
				dx *= -1;
			}
			if (dy < 0) {
				const temp = y0;
				y0 = y1;
				y1 = temp;
				dy *= -1;
			}
		}
		const colorStops = this.colorStops.length ? this.colorStops : emptyColorStops;
		const defaultSize = this._textureSize;
		const { canvas, context } = getCanvas(defaultSize, 1);
		const gradient = !flip ? context.createLinearGradient(0, 0, this._textureSize, 0) : context.createLinearGradient(this._textureSize, 0, 0, 0);
		addColorStops(gradient, colorStops);
		context.fillStyle = gradient;
		context.fillRect(0, 0, defaultSize, 1);
		this.texture = new Texture({ source: new ImageSource({
			resource: canvas,
			addressMode: this._wrapMode
		}) });
		const dist = Math.sqrt(dx * dx + dy * dy);
		const angle = Math.atan2(dy, dx);
		const m = new Matrix();
		m.scale(dist / defaultSize, 1);
		m.rotate(angle);
		m.translate(x0, y0);
		if (this.textureSpace === "local") m.scale(defaultSize, defaultSize);
		this.transform = m;
	}
	/**
	* Builds the internal texture and transform for the gradient.
	* Called automatically when the gradient is first used.
	* @internal
	*/
	buildGradient() {
		if (!this.texture) this._tick++;
		if (this.type === "linear") this.buildLinearGradient();
		else this.buildRadialGradient();
	}
	/**
	* Builds the internal texture and transform for the radial gradient.
	* Called automatically when the gradient is first used.
	* @internal
	*/
	buildRadialGradient() {
		if (this.texture) return;
		const colorStops = this.colorStops.length ? this.colorStops : emptyColorStops;
		const defaultSize = this._textureSize;
		const { canvas, context } = getCanvas(defaultSize, defaultSize);
		const { x: x0, y: y0 } = this.center;
		const { x: x1, y: y1 } = this.outerCenter;
		const r0 = this.innerRadius;
		const r1 = this.outerRadius;
		const ox = x1 - r1;
		const oy = y1 - r1;
		const scale = defaultSize / (r1 * 2);
		const cx = (x0 - ox) * scale;
		const cy = (y0 - oy) * scale;
		const gradient = context.createRadialGradient(cx, cy, r0 * scale, (x1 - ox) * scale, (y1 - oy) * scale, r1 * scale);
		addColorStops(gradient, colorStops);
		context.fillStyle = colorStops[colorStops.length - 1].color;
		context.fillRect(0, 0, defaultSize, defaultSize);
		context.fillStyle = gradient;
		context.translate(cx, cy);
		context.rotate(this.rotation);
		context.scale(1, this.scale);
		context.translate(-cx, -cy);
		context.fillRect(0, 0, defaultSize, defaultSize);
		this.texture = new Texture({ source: new ImageSource({
			resource: canvas,
			addressMode: this._wrapMode
		}) });
		const m = new Matrix();
		if (this.textureSpace === "local") m.scale(2 * r1, 2 * r1);
		else m.scale(1 / scale, 1 / scale);
		m.translate(ox, oy);
		this.transform = m;
	}
	/** Destroys the gradient, releasing resources. This will also destroy the internal texture. */
	destroy() {
		this.texture?.destroy(true);
		this.texture = null;
		this.transform = null;
		this.colorStops = [];
		this.start = null;
		this.end = null;
		this.center = null;
		this.outerCenter = null;
	}
	/**
	* Returns a unique key for this gradient instance.
	* This key is used for caching and texture management.
	* @returns {string} Unique key for the gradient
	*/
	get styleKey() {
		return `fill-gradient-${this.uid}-${this._tick}`;
	}
};
/** Default options for creating a gradient fill */
_FillGradient.defaultLinearOptions = {
	start: {
		x: 0,
		y: 0
	},
	end: {
		x: 0,
		y: 1
	},
	colorStops: [],
	textureSpace: "local",
	type: "linear",
	textureSize: 256,
	wrapMode: "clamp-to-edge"
};
/** Default options for creating a radial gradient fill */
_FillGradient.defaultRadialOptions = {
	center: {
		x: .5,
		y: .5
	},
	innerRadius: 0,
	outerRadius: .5,
	colorStops: [],
	scale: 1,
	rotation: 0,
	textureSpace: "local",
	type: "radial",
	textureSize: 256,
	wrapMode: "clamp-to-edge"
};
var FillGradient = _FillGradient;
function addColorStops(gradient, colorStops) {
	for (let i = 0; i < colorStops.length; i++) {
		const stop = colorStops[i];
		gradient.addColorStop(stop.offset, stop.color);
	}
}
function getCanvas(width, height) {
	const canvas = DOMAdapter.get().createCanvas(width, height);
	return {
		canvas,
		context: canvas.getContext("2d")
	};
}
function ensureGradientOptions(args) {
	let options = args[0] ?? {};
	if (typeof options === "number" || args[1]) {
		deprecation("8.5.2", `use options object instead`);
		options = {
			type: "linear",
			start: {
				x: args[0],
				y: args[1]
			},
			end: {
				x: args[2],
				y: args[3]
			},
			textureSpace: args[4],
			textureSize: args[5] ?? FillGradient.defaultLinearOptions.textureSize
		};
	}
	return options;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/utils/generateTextureFillMatrix.mjs
var tempTextureMatrix$2 = new Matrix();
var tempRect$1 = new Rectangle();
var tempUvMatrix$1 = new Matrix();
function generateTextureMatrix(out, style, shape, matrix) {
	const textureMatrix = style.matrix ? out.copyFrom(style.matrix).invert() : out.identity();
	if (style.textureSpace === "local") {
		const bounds = shape.getBounds(tempRect$1);
		if (style.width) bounds.pad(style.width);
		const { x: tx, y: ty } = bounds;
		const sx = 1 / bounds.width;
		const sy = 1 / bounds.height;
		const mTx = -tx * sx;
		const mTy = -ty * sy;
		const a1 = textureMatrix.a;
		const b1 = textureMatrix.b;
		const c1 = textureMatrix.c;
		const d1 = textureMatrix.d;
		textureMatrix.a *= sx;
		textureMatrix.b *= sx;
		textureMatrix.c *= sy;
		textureMatrix.d *= sy;
		textureMatrix.tx = mTx * a1 + mTy * c1 + textureMatrix.tx;
		textureMatrix.ty = mTx * b1 + mTy * d1 + textureMatrix.ty;
	} else if (style.texture.rotate) {
		const { uvs, orig } = style.texture;
		textureMatrix.scale(1 / orig.width, 1 / orig.height);
		textureMatrix.prepend(tempUvMatrix$1.set(uvs.x1 - uvs.x0, uvs.y1 - uvs.y0, uvs.x3 - uvs.x0, uvs.y3 - uvs.y0, uvs.x0, uvs.y0));
	} else {
		textureMatrix.translate(style.texture.frame.x, style.texture.frame.y);
		textureMatrix.scale(1 / style.texture.source.width, 1 / style.texture.source.height);
	}
	const sourceStyle = style.texture.source.style;
	if (!(style.fill instanceof FillGradient) && sourceStyle.addressMode === "clamp-to-edge") {
		sourceStyle.addressMode = "repeat";
		sourceStyle.update();
	}
	if (matrix) textureMatrix.append(tempTextureMatrix$2.copyFrom(matrix).invert());
	return textureMatrix;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/utils/buildContextBatches.mjs
var shapeBuilders = {};
extensions.handleByMap(ExtensionType.ShapeBuilder, shapeBuilders);
extensions.add(buildRectangle, buildPolygon, buildTriangle, buildCircle, buildEllipse, buildRoundedRectangle);
var tempRect = new Rectangle();
var tempTextureMatrix$1 = new Matrix();
function buildContextBatches(context, gpuContext) {
	const { geometryData, batches } = gpuContext;
	batches.length = 0;
	geometryData.indices.length = 0;
	geometryData.vertices.length = 0;
	geometryData.uvs.length = 0;
	for (let i = 0; i < context.instructions.length; i++) {
		const instruction = context.instructions[i];
		if (instruction.action === "texture") addTextureToGeometryData(instruction.data, batches, geometryData);
		else if (instruction.action === "fill" || instruction.action === "stroke") {
			const isStroke = instruction.action === "stroke";
			const shapePath = instruction.data.path.shapePath;
			const style = instruction.data.style;
			const hole = instruction.data.hole;
			if (isStroke && hole) addShapePathToGeometryData(hole.shapePath, style, true, batches, geometryData);
			if (hole) shapePath.shapePrimitives[shapePath.shapePrimitives.length - 1].holes = hole.shapePath.shapePrimitives;
			addShapePathToGeometryData(shapePath, style, isStroke, batches, geometryData);
		}
	}
}
function addTextureToGeometryData(data, batches, geometryData) {
	const points = [];
	const build = shapeBuilders.rectangle;
	const rect = tempRect;
	rect.x = data.dx;
	rect.y = data.dy;
	rect.width = data.dw;
	rect.height = data.dh;
	const matrix = data.transform;
	if (!build.build(rect, points)) return;
	const { vertices, uvs, indices } = geometryData;
	const indexOffset = indices.length;
	const vertOffset = vertices.length / 2;
	if (matrix) transformVertices(points, matrix);
	build.triangulate(points, vertices, 2, vertOffset, indices, indexOffset);
	const texture = data.image;
	const textureUvs = texture.uvs;
	uvs.push(textureUvs.x0, textureUvs.y0, textureUvs.x1, textureUvs.y1, textureUvs.x3, textureUvs.y3, textureUvs.x2, textureUvs.y2);
	const graphicsBatch = BigPool.get(BatchableGraphics);
	graphicsBatch.indexOffset = indexOffset;
	graphicsBatch.indexSize = indices.length - indexOffset;
	graphicsBatch.attributeOffset = vertOffset;
	graphicsBatch.attributeSize = vertices.length / 2 - vertOffset;
	graphicsBatch.baseColor = data.style;
	graphicsBatch.alpha = data.alpha;
	graphicsBatch.texture = texture;
	graphicsBatch.geometryData = geometryData;
	batches.push(graphicsBatch);
}
function addShapePathToGeometryData(shapePath, style, isStroke, batches, geometryData) {
	const { vertices, uvs, indices } = geometryData;
	shapePath.shapePrimitives.forEach(({ shape, transform: matrix, holes }) => {
		const points = [];
		const build = shapeBuilders[shape.type];
		if (!build.build(shape, points)) return;
		const indexOffset = indices.length;
		const vertOffset = vertices.length / 2;
		let topology = "triangle-list";
		if (matrix) transformVertices(points, matrix);
		if (!isStroke) {
			if (holes) {
				const holeIndices = [];
				const otherPoints = points.slice();
				getHoleArrays(holes).forEach((holePoints) => {
					holeIndices.push(otherPoints.length / 2);
					otherPoints.push(...holePoints);
				});
				triangulateWithHoles(otherPoints, holeIndices, vertices, 2, vertOffset, indices, indexOffset);
			} else build.triangulate(points, vertices, 2, vertOffset, indices, indexOffset);
		} else {
			const close = shape.closePath ?? true;
			const lineStyle = style;
			if (!lineStyle.pixelLine) buildLine(points, lineStyle, false, close, vertices, indices);
			else {
				buildPixelLine(points, close, vertices, indices);
				topology = "line-list";
			}
		}
		const uvsOffset = uvs.length / 2;
		const texture = style.texture;
		if (texture !== Texture.WHITE) {
			const textureMatrix = generateTextureMatrix(tempTextureMatrix$1, style, shape, matrix);
			buildUvs(vertices, 2, vertOffset, uvs, uvsOffset, 2, vertices.length / 2 - vertOffset, textureMatrix);
		} else buildSimpleUvs(uvs, uvsOffset, 2, vertices.length / 2 - vertOffset);
		const graphicsBatch = BigPool.get(BatchableGraphics);
		graphicsBatch.indexOffset = indexOffset;
		graphicsBatch.indexSize = indices.length - indexOffset;
		graphicsBatch.attributeOffset = vertOffset;
		graphicsBatch.attributeSize = vertices.length / 2 - vertOffset;
		graphicsBatch.baseColor = style.color;
		graphicsBatch.alpha = style.alpha;
		graphicsBatch.texture = texture;
		graphicsBatch.geometryData = geometryData;
		graphicsBatch.topology = topology;
		batches.push(graphicsBatch);
	});
}
function getHoleArrays(holePrimitives) {
	const holeArrays = [];
	for (let k = 0; k < holePrimitives.length; k++) {
		const holePrimitive = holePrimitives[k].shape;
		const holePoints = [];
		if (shapeBuilders[holePrimitive.type].build(holePrimitive, holePoints)) holeArrays.push(holePoints);
	}
	return holeArrays;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/GraphicsContextSystem.mjs
var GpuGraphicsContext = class extends AbstractGpuGraphicsContext {
	constructor() {
		super(...arguments);
		this.geometryData = {
			vertices: [],
			uvs: [],
			indices: []
		};
	}
	reset() {
		super.reset();
		this.geometryData.indices.length = 0;
		this.geometryData.vertices.length = 0;
		this.geometryData.uvs.length = 0;
	}
	destroy() {
		super.destroy();
		this.geometryData = null;
	}
};
var GraphicsContextRenderData = class extends AbstractGraphicsContextRenderData {
	/**
	* @deprecated since version 8.0.0
	* Use `batcher.geometry` instead.
	* @see {Batcher#geometry}
	*/
	get geometry() {
		deprecation(v8_3_4, "GraphicsContextRenderData#geometry is deprecated, please use batcher.geometry instead.");
		return this.batcher.geometry;
	}
	_createBatcher(maxTextures) {
		return new DefaultBatcher({ maxTextures });
	}
};
var _GraphicsContextSystem = class _GraphicsContextSystem extends AbstractGraphicsContextSystem {
	constructor(renderer) {
		super(renderer, "graphicsContext");
	}
	/**
	* Runner init called, update the default options
	* @ignore
	*/
	init(options) {
		_GraphicsContextSystem.defaultOptions.bezierSmoothness = options?.bezierSmoothness ?? _GraphicsContextSystem.defaultOptions.bezierSmoothness;
	}
	_createGpuContext() {
		return new GpuGraphicsContext();
	}
	_buildContextData(context, gpuContext) {
		buildContextBatches(context, gpuContext);
	}
	_getGeometrySize(gpuContext) {
		const { vertices, indices } = gpuContext.geometryData;
		return {
			attributes: vertices.length,
			indices: indices.length
		};
	}
	_getRenderData(maxTextures) {
		return BigPool.get(GraphicsContextRenderData, { maxTextures });
	}
};
/** @ignore */
_GraphicsContextSystem.extension = {
	type: [ExtensionType.WebGLSystem, ExtensionType.WebGPUSystem],
	name: "graphicsContext"
};
/** The default options for the GraphicsContextSystem. */
_GraphicsContextSystem.defaultOptions = { 
/**
* A value from 0 to 1 that controls the smoothness of bezier curves (the higher the smoother)
* @default 0.5
*/
bezierSmoothness: .5 };
var GraphicsContextSystem = _GraphicsContextSystem;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildAdaptiveBezier.mjs
var RECURSION_LIMIT$1 = 8;
var FLT_EPSILON$1 = 1.1920929e-7;
var PATH_DISTANCE_EPSILON$1 = 1;
function buildAdaptiveBezier(points, sX, sY, cp1x, cp1y, cp2x, cp2y, eX, eY, smoothness) {
	let distanceTolerance = (PATH_DISTANCE_EPSILON$1 - Math.min(.99, Math.max(0, smoothness ?? GraphicsContextSystem.defaultOptions.bezierSmoothness))) / 1;
	distanceTolerance *= distanceTolerance;
	begin$1(sX, sY, cp1x, cp1y, cp2x, cp2y, eX, eY, points, distanceTolerance);
	return points;
}
function begin$1(sX, sY, cp1x, cp1y, cp2x, cp2y, eX, eY, points, distanceTolerance) {
	recursive$1(sX, sY, cp1x, cp1y, cp2x, cp2y, eX, eY, points, distanceTolerance, 0);
	points.push(eX, eY);
}
function recursive$1(x1, y1, x2, y2, x3, y3, x4, y4, points, distanceTolerance, level) {
	if (level > RECURSION_LIMIT$1) return;
	const x12 = (x1 + x2) / 2;
	const y12 = (y1 + y2) / 2;
	const x23 = (x2 + x3) / 2;
	const y23 = (y2 + y3) / 2;
	const x34 = (x3 + x4) / 2;
	const y34 = (y3 + y4) / 2;
	const x123 = (x12 + x23) / 2;
	const y123 = (y12 + y23) / 2;
	const x234 = (x23 + x34) / 2;
	const y234 = (y23 + y34) / 2;
	const x1234 = (x123 + x234) / 2;
	const y1234 = (y123 + y234) / 2;
	if (level > 0) {
		let dx = x4 - x1;
		let dy = y4 - y1;
		const d2 = Math.abs((x2 - x4) * dy - (y2 - y4) * dx);
		const d3 = Math.abs((x3 - x4) * dy - (y3 - y4) * dx);
		if (d2 > FLT_EPSILON$1 && d3 > FLT_EPSILON$1) {
			if ((d2 + d3) * (d2 + d3) <= distanceTolerance * (dx * dx + dy * dy)) {
				points.push(x1234, y1234);
				return;
			}
		} else if (d2 > FLT_EPSILON$1) {
			if (d2 * d2 <= distanceTolerance * (dx * dx + dy * dy)) {
				points.push(x1234, y1234);
				return;
			}
		} else if (d3 > FLT_EPSILON$1) {
			if (d3 * d3 <= distanceTolerance * (dx * dx + dy * dy)) {
				points.push(x1234, y1234);
				return;
			}
		} else {
			dx = x1234 - (x1 + x4) / 2;
			dy = y1234 - (y1 + y4) / 2;
			if (dx * dx + dy * dy <= distanceTolerance) {
				points.push(x1234, y1234);
				return;
			}
		}
	}
	recursive$1(x1, y1, x12, y12, x123, y123, x1234, y1234, points, distanceTolerance, level + 1);
	recursive$1(x1234, y1234, x234, y234, x34, y34, x4, y4, points, distanceTolerance, level + 1);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildAdaptiveQuadratic.mjs
var RECURSION_LIMIT = 8;
var FLT_EPSILON = 1.1920929e-7;
var PATH_DISTANCE_EPSILON = 1;
function buildAdaptiveQuadratic(points, sX, sY, cp1x, cp1y, eX, eY, smoothness) {
	let distanceTolerance = (PATH_DISTANCE_EPSILON - Math.min(.99, Math.max(0, smoothness ?? GraphicsContextSystem.defaultOptions.bezierSmoothness))) / 1;
	distanceTolerance *= distanceTolerance;
	begin(sX, sY, cp1x, cp1y, eX, eY, points, distanceTolerance);
	return points;
}
function begin(sX, sY, cp1x, cp1y, eX, eY, points, distanceTolerance) {
	recursive(points, sX, sY, cp1x, cp1y, eX, eY, distanceTolerance, 0);
	points.push(eX, eY);
}
function recursive(points, x1, y1, x2, y2, x3, y3, distanceTolerance, level) {
	if (level > RECURSION_LIMIT) return;
	const x12 = (x1 + x2) / 2;
	const y12 = (y1 + y2) / 2;
	const x23 = (x2 + x3) / 2;
	const y23 = (y2 + y3) / 2;
	const x123 = (x12 + x23) / 2;
	const y123 = (y12 + y23) / 2;
	let dx = x3 - x1;
	let dy = y3 - y1;
	const d = Math.abs((x2 - x3) * dy - (y2 - y3) * dx);
	if (d > FLT_EPSILON) {
		if (d * d <= distanceTolerance * (dx * dx + dy * dy)) {
			points.push(x123, y123);
			return;
		}
	} else {
		dx = x123 - (x1 + x3) / 2;
		dy = y123 - (y1 + y3) / 2;
		if (dx * dx + dy * dy <= distanceTolerance) {
			points.push(x123, y123);
			return;
		}
	}
	recursive(points, x1, y1, x12, y12, x123, y123, distanceTolerance, level + 1);
	recursive(points, x123, y123, x23, y23, x3, y3, distanceTolerance, level + 1);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildArc.mjs
function buildArc(points, x, y, radius, start, end, clockwise, steps) {
	let dist = Math.abs(start - end);
	if (!clockwise && start > end) dist = 2 * Math.PI - dist;
	else if (clockwise && end > start) dist = 2 * Math.PI - dist;
	steps || (steps = Math.max(6, Math.floor(6 * Math.pow(radius, 1 / 3) * (dist / Math.PI))));
	steps = Math.max(steps, 3);
	let f = dist / steps;
	let t = start;
	f *= clockwise ? -1 : 1;
	for (let i = 0; i < steps + 1; i++) {
		const cs = Math.cos(t);
		const sn = Math.sin(t);
		const nx = x + cs * radius;
		const ny = y + sn * radius;
		points.push(nx, ny);
		t += f;
	}
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildArcTo.mjs
function buildArcTo(points, x1, y1, x2, y2, radius) {
	const fromX = points[points.length - 2];
	const a1 = points[points.length - 1] - y1;
	const b1 = fromX - x1;
	const a2 = y2 - y1;
	const b2 = x2 - x1;
	const mm = Math.abs(a1 * b2 - b1 * a2);
	if (mm < 1e-8 || radius === 0) {
		if (points[points.length - 2] !== x1 || points[points.length - 1] !== y1) points.push(x1, y1);
		return;
	}
	const dd = a1 * a1 + b1 * b1;
	const cc = a2 * a2 + b2 * b2;
	const tt = a1 * a2 + b1 * b2;
	const k1 = radius * Math.sqrt(dd) / mm;
	const k2 = radius * Math.sqrt(cc) / mm;
	const j1 = k1 * tt / dd;
	const j2 = k2 * tt / cc;
	const cx = k1 * b2 + k2 * b1;
	const cy = k1 * a2 + k2 * a1;
	const px = b1 * (k2 + j1);
	const py = a1 * (k2 + j1);
	const qx = b2 * (k1 + j2);
	const qy = a2 * (k1 + j2);
	const startAngle = Math.atan2(py - cy, px - cx);
	const endAngle = Math.atan2(qy - cy, qx - cx);
	buildArc(points, cx + x1, cy + y1, radius, startAngle, endAngle, b1 * a2 > b2 * a1);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/buildCommands/buildArcToSvg.mjs
var TAU = Math.PI * 2;
var out = {
	centerX: 0,
	centerY: 0,
	ang1: 0,
	ang2: 0
};
var mapToEllipse = ({ x, y }, rx, ry, cosPhi, sinPhi, centerX, centerY, out2) => {
	x *= rx;
	y *= ry;
	const xp = cosPhi * x - sinPhi * y;
	const yp = sinPhi * x + cosPhi * y;
	out2.x = xp + centerX;
	out2.y = yp + centerY;
	return out2;
};
function approxUnitArc(ang1, ang2) {
	const a1 = ang2 === -1.5707963267948966 ? -.551915024494 : 4 / 3 * Math.tan(ang2 / 4);
	const a = ang2 === 1.5707963267948966 ? .551915024494 : a1;
	const x1 = Math.cos(ang1);
	const y1 = Math.sin(ang1);
	const x2 = Math.cos(ang1 + ang2);
	const y2 = Math.sin(ang1 + ang2);
	return [
		{
			x: x1 - y1 * a,
			y: y1 + x1 * a
		},
		{
			x: x2 + y2 * a,
			y: y2 - x2 * a
		},
		{
			x: x2,
			y: y2
		}
	];
}
var vectorAngle = (ux, uy, vx, vy) => {
	const sign = ux * vy - uy * vx < 0 ? -1 : 1;
	let dot = ux * vx + uy * vy;
	if (dot > 1) dot = 1;
	if (dot < -1) dot = -1;
	return sign * Math.acos(dot);
};
var getArcCenter = (px, py, cx, cy, rx, ry, largeArcFlag, sweepFlag, sinPhi, cosPhi, pxp, pyp, out2) => {
	const rxSq = Math.pow(rx, 2);
	const rySq = Math.pow(ry, 2);
	const pxpSq = Math.pow(pxp, 2);
	const pypSq = Math.pow(pyp, 2);
	let radicant = rxSq * rySq - rxSq * pypSq - rySq * pxpSq;
	if (radicant < 0) radicant = 0;
	radicant /= rxSq * pypSq + rySq * pxpSq;
	radicant = Math.sqrt(radicant) * (largeArcFlag === sweepFlag ? -1 : 1);
	const centerXp = radicant * rx / ry * pyp;
	const centerYp = radicant * -ry / rx * pxp;
	const centerX = cosPhi * centerXp - sinPhi * centerYp + (px + cx) / 2;
	const centerY = sinPhi * centerXp + cosPhi * centerYp + (py + cy) / 2;
	const vx1 = (pxp - centerXp) / rx;
	const vy1 = (pyp - centerYp) / ry;
	const vx2 = (-pxp - centerXp) / rx;
	const vy2 = (-pyp - centerYp) / ry;
	const ang1 = vectorAngle(1, 0, vx1, vy1);
	let ang2 = vectorAngle(vx1, vy1, vx2, vy2);
	if (sweepFlag === 0 && ang2 > 0) ang2 -= TAU;
	if (sweepFlag === 1 && ang2 < 0) ang2 += TAU;
	out2.centerX = centerX;
	out2.centerY = centerY;
	out2.ang1 = ang1;
	out2.ang2 = ang2;
};
function buildArcToSvg(points, px, py, cx, cy, rx, ry, xAxisRotation = 0, largeArcFlag = 0, sweepFlag = 0) {
	if (rx === 0 || ry === 0) return;
	const sinPhi = Math.sin(xAxisRotation * TAU / 360);
	const cosPhi = Math.cos(xAxisRotation * TAU / 360);
	const pxp = cosPhi * (px - cx) / 2 + sinPhi * (py - cy) / 2;
	const pyp = -sinPhi * (px - cx) / 2 + cosPhi * (py - cy) / 2;
	if (pxp === 0 && pyp === 0) return;
	rx = Math.abs(rx);
	ry = Math.abs(ry);
	const lambda = Math.pow(pxp, 2) / Math.pow(rx, 2) + Math.pow(pyp, 2) / Math.pow(ry, 2);
	if (lambda > 1) {
		rx *= Math.sqrt(lambda);
		ry *= Math.sqrt(lambda);
	}
	getArcCenter(px, py, cx, cy, rx, ry, largeArcFlag, sweepFlag, sinPhi, cosPhi, pxp, pyp, out);
	let { ang1, ang2 } = out;
	const { centerX, centerY } = out;
	let ratio = Math.abs(ang2) / (TAU / 4);
	if (Math.abs(1 - ratio) < 1e-7) ratio = 1;
	const segments = Math.max(Math.ceil(ratio), 1);
	ang2 /= segments;
	let lastX = points[points.length - 2];
	let lastY = points[points.length - 1];
	const outCurvePoint = {
		x: 0,
		y: 0
	};
	for (let i = 0; i < segments; i++) {
		const curve = approxUnitArc(ang1, ang2);
		const { x: x1, y: y1 } = mapToEllipse(curve[0], rx, ry, cosPhi, sinPhi, centerX, centerY, outCurvePoint);
		const { x: x2, y: y2 } = mapToEllipse(curve[1], rx, ry, cosPhi, sinPhi, centerX, centerY, outCurvePoint);
		const { x, y } = mapToEllipse(curve[2], rx, ry, cosPhi, sinPhi, centerX, centerY, outCurvePoint);
		buildAdaptiveBezier(points, lastX, lastY, x1, y1, x2, y2, x, y);
		lastX = x;
		lastY = y;
		ang1 += ang2;
	}
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/path/roundShape.mjs
function roundedShapeArc(g, points, radius) {
	const vecFrom = (p, pp) => {
		const x = pp.x - p.x;
		const y = pp.y - p.y;
		const len = Math.sqrt(x * x + y * y);
		return {
			len,
			nx: x / len,
			ny: y / len
		};
	};
	const sharpCorner = (i, p) => {
		if (i === 0) g.moveTo(p.x, p.y);
		else g.lineTo(p.x, p.y);
	};
	let p1 = points[points.length - 1];
	for (let i = 0; i < points.length; i++) {
		const p2 = points[i % points.length];
		const pRadius = p2.radius ?? radius;
		if (pRadius <= 0) {
			sharpCorner(i, p2);
			p1 = p2;
			continue;
		}
		const p3 = points[(i + 1) % points.length];
		const v1 = vecFrom(p2, p1);
		const v2 = vecFrom(p2, p3);
		if (v1.len < 1e-4 || v2.len < 1e-4) {
			sharpCorner(i, p2);
			p1 = p2;
			continue;
		}
		let angle = Math.asin(v1.nx * v2.ny - v1.ny * v2.nx);
		let radDirection = 1;
		let drawDirection = false;
		if (v1.nx * v2.nx - v1.ny * -v2.ny < 0) {
			if (angle < 0) angle = Math.PI + angle;
			else {
				angle = Math.PI - angle;
				radDirection = -1;
				drawDirection = true;
			}
		} else if (angle > 0) {
			radDirection = -1;
			drawDirection = true;
		}
		const halfAngle = angle / 2;
		let cRadius;
		let lenOut = Math.abs(Math.cos(halfAngle) * pRadius / Math.sin(halfAngle));
		if (lenOut > Math.min(v1.len / 2, v2.len / 2)) {
			lenOut = Math.min(v1.len / 2, v2.len / 2);
			cRadius = Math.abs(lenOut * Math.sin(halfAngle) / Math.cos(halfAngle));
		} else cRadius = pRadius;
		const cX = p2.x + v2.nx * lenOut + -v2.ny * cRadius * radDirection;
		const cY = p2.y + v2.ny * lenOut + v2.nx * cRadius * radDirection;
		const startAngle = Math.atan2(v1.ny, v1.nx) + Math.PI / 2 * radDirection;
		const endAngle = Math.atan2(v2.ny, v2.nx) - Math.PI / 2 * radDirection;
		if (i === 0) g.moveTo(cX + Math.cos(startAngle) * cRadius, cY + Math.sin(startAngle) * cRadius);
		g.arc(cX, cY, cRadius, startAngle, endAngle, drawDirection);
		p1 = p2;
	}
}
function roundedShapeQuadraticCurve(g, points, radius, smoothness) {
	const distance = (p1, p2) => Math.sqrt((p1.x - p2.x) ** 2 + (p1.y - p2.y) ** 2);
	const pointLerp = (p1, p2, t) => ({
		x: p1.x + (p2.x - p1.x) * t,
		y: p1.y + (p2.y - p1.y) * t
	});
	const numPoints = points.length;
	for (let i = 0; i < numPoints; i++) {
		const thisPoint = points[(i + 1) % numPoints];
		const pRadius = thisPoint.radius ?? radius;
		if (pRadius <= 0) {
			if (i === 0) g.moveTo(thisPoint.x, thisPoint.y);
			else g.lineTo(thisPoint.x, thisPoint.y);
			continue;
		}
		const lastPoint = points[i];
		const nextPoint = points[(i + 2) % numPoints];
		const lastEdgeLength = distance(lastPoint, thisPoint);
		let start;
		if (lastEdgeLength < 1e-4) start = thisPoint;
		else start = pointLerp(thisPoint, lastPoint, Math.min(lastEdgeLength / 2, pRadius) / lastEdgeLength);
		const nextEdgeLength = distance(nextPoint, thisPoint);
		let end;
		if (nextEdgeLength < 1e-4) end = thisPoint;
		else end = pointLerp(thisPoint, nextPoint, Math.min(nextEdgeLength / 2, pRadius) / nextEdgeLength);
		if (i === 0) g.moveTo(start.x, start.y);
		else g.lineTo(start.x, start.y);
		g.quadraticCurveTo(thisPoint.x, thisPoint.y, end.x, end.y, smoothness);
	}
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/path/ShapePath.mjs
var tempRectangle = new Rectangle();
var ShapePath = class {
	constructor(graphicsPath2D) {
		/** The list of shape primitives that make up the path. */
		this.shapePrimitives = [];
		this._currentPoly = null;
		this._bounds = new Bounds();
		this._graphicsPath2D = graphicsPath2D;
		this.signed = graphicsPath2D.checkForHoles;
	}
	/**
	* Sets the starting point for a new sub-path. Any subsequent drawing commands are considered part of this path.
	* @param x - The x-coordinate for the starting point.
	* @param y - The y-coordinate for the starting point.
	* @returns The instance of the current object for chaining.
	*/
	moveTo(x, y) {
		this.startPoly(x, y);
		return this;
	}
	/**
	* Connects the current point to a new point with a straight line. This method updates the current path.
	* @param x - The x-coordinate of the new point to connect to.
	* @param y - The y-coordinate of the new point to connect to.
	* @returns The instance of the current object for chaining.
	*/
	lineTo(x, y) {
		this._ensurePoly();
		const points = this._currentPoly.points;
		const fromX = points[points.length - 2];
		const fromY = points[points.length - 1];
		if (fromX !== x || fromY !== y) points.push(x, y);
		return this;
	}
	/**
	* Adds an arc to the path. The arc is centered at (x, y)
	*  position with radius `radius` starting at `startAngle` and ending at `endAngle`.
	* @param x - The x-coordinate of the arc's center.
	* @param y - The y-coordinate of the arc's center.
	* @param radius - The radius of the arc.
	* @param startAngle - The starting angle of the arc, in radians.
	* @param endAngle - The ending angle of the arc, in radians.
	* @param counterclockwise - Specifies whether the arc should be drawn in the anticlockwise direction. False by default.
	* @returns The instance of the current object for chaining.
	*/
	arc(x, y, radius, startAngle, endAngle, counterclockwise) {
		this._ensurePoly(false);
		const points = this._currentPoly.points;
		buildArc(points, x, y, radius, startAngle, endAngle, counterclockwise);
		return this;
	}
	/**
	* Adds an arc to the path with the arc tangent to the line joining two specified points.
	* The arc radius is specified by `radius`.
	* @param x1 - The x-coordinate of the first point.
	* @param y1 - The y-coordinate of the first point.
	* @param x2 - The x-coordinate of the second point.
	* @param y2 - The y-coordinate of the second point.
	* @param radius - The radius of the arc.
	* @returns The instance of the current object for chaining.
	*/
	arcTo(x1, y1, x2, y2, radius) {
		this._ensurePoly();
		const points = this._currentPoly.points;
		buildArcTo(points, x1, y1, x2, y2, radius);
		return this;
	}
	/**
	* Adds an SVG-style arc to the path, allowing for elliptical arcs based on the SVG spec.
	* @param rx - The x-radius of the ellipse.
	* @param ry - The y-radius of the ellipse.
	* @param xAxisRotation - The rotation of the ellipse's x-axis relative
	* to the x-axis of the coordinate system, in degrees.
	* @param largeArcFlag - Determines if the arc should be greater than or less than 180 degrees.
	* @param sweepFlag - Determines if the arc should be swept in a positive angle direction.
	* @param x - The x-coordinate of the arc's end point.
	* @param y - The y-coordinate of the arc's end point.
	* @returns The instance of the current object for chaining.
	*/
	arcToSvg(rx, ry, xAxisRotation, largeArcFlag, sweepFlag, x, y) {
		const points = this._currentPoly.points;
		buildArcToSvg(points, this._currentPoly.lastX, this._currentPoly.lastY, x, y, rx, ry, xAxisRotation, largeArcFlag, sweepFlag);
		return this;
	}
	/**
	* Adds a cubic Bezier curve to the path.
	* It requires three points: the first two are control points and the third one is the end point.
	* The starting point is the last point in the current path.
	* @param cp1x - The x-coordinate of the first control point.
	* @param cp1y - The y-coordinate of the first control point.
	* @param cp2x - The x-coordinate of the second control point.
	* @param cp2y - The y-coordinate of the second control point.
	* @param x - The x-coordinate of the end point.
	* @param y - The y-coordinate of the end point.
	* @param smoothness - Optional parameter to adjust the smoothness of the curve.
	* @returns The instance of the current object for chaining.
	*/
	bezierCurveTo(cp1x, cp1y, cp2x, cp2y, x, y, smoothness) {
		this._ensurePoly();
		const currentPoly = this._currentPoly;
		buildAdaptiveBezier(this._currentPoly.points, currentPoly.lastX, currentPoly.lastY, cp1x, cp1y, cp2x, cp2y, x, y, smoothness);
		return this;
	}
	/**
	* Adds a quadratic curve to the path. It requires two points: the control point and the end point.
	* The starting point is the last point in the current path.
	* @param cp1x - The x-coordinate of the control point.
	* @param cp1y - The y-coordinate of the control point.
	* @param x - The x-coordinate of the end point.
	* @param y - The y-coordinate of the end point.
	* @param smoothing - Optional parameter to adjust the smoothness of the curve.
	* @returns The instance of the current object for chaining.
	*/
	quadraticCurveTo(cp1x, cp1y, x, y, smoothing) {
		this._ensurePoly();
		const currentPoly = this._currentPoly;
		buildAdaptiveQuadratic(this._currentPoly.points, currentPoly.lastX, currentPoly.lastY, cp1x, cp1y, x, y, smoothing);
		return this;
	}
	/**
	* Closes the current path by drawing a straight line back to the start.
	* If the shape is already closed or there are no points in the path, this method does nothing.
	* @returns The instance of the current object for chaining.
	*/
	closePath() {
		this.endPoly(true);
		return this;
	}
	/**
	* Adds another path to the current path. This method allows for the combination of multiple paths into one.
	* @param path - The `GraphicsPath` object representing the path to add.
	* @param transform - An optional `Matrix` object to apply a transformation to the path before adding it.
	* @returns The instance of the current object for chaining.
	*/
	addPath(path, transform) {
		this.endPoly();
		if (transform && !transform.isIdentity()) {
			path = path.clone(true);
			path.transform(transform);
		}
		const shapePrimitives = this.shapePrimitives;
		const start = shapePrimitives.length;
		for (let i = 0; i < path.instructions.length; i++) {
			const instruction = path.instructions[i];
			this[instruction.action](...instruction.data);
		}
		if (path.checkForHoles && shapePrimitives.length - start > 1) {
			let mainShape = null;
			for (let i = start; i < shapePrimitives.length; i++) {
				const shapePrimitive = shapePrimitives[i];
				if (shapePrimitive.shape.type === "polygon") {
					const polygon = shapePrimitive.shape;
					const mainPolygon = mainShape?.shape;
					if (mainPolygon && mainPolygon.containsPolygon(polygon)) {
						mainShape.holes || (mainShape.holes = []);
						mainShape.holes.push(shapePrimitive);
						shapePrimitives.copyWithin(i, i + 1);
						shapePrimitives.length--;
						i--;
					} else mainShape = shapePrimitive;
				}
			}
		}
		return this;
	}
	/**
	* Finalizes the drawing of the current path. Optionally, it can close the path.
	* @param closePath - A boolean indicating whether to close the path after finishing. False by default.
	*/
	finish(closePath = false) {
		this.endPoly(closePath);
	}
	/**
	* Draws a rectangle shape. This method adds a new rectangle path to the current drawing.
	* @param x - The x-coordinate of the top-left corner of the rectangle.
	* @param y - The y-coordinate of the top-left corner of the rectangle.
	* @param w - The width of the rectangle.
	* @param h - The height of the rectangle.
	* @param transform - An optional `Matrix` object to apply a transformation to the rectangle.
	* @returns The instance of the current object for chaining.
	*/
	rect(x, y, w, h, transform) {
		this.drawShape(new Rectangle(x, y, w, h), transform);
		return this;
	}
	/**
	* Draws a circle shape. This method adds a new circle path to the current drawing.
	* @param x - The x-coordinate of the center of the circle.
	* @param y - The y-coordinate of the center of the circle.
	* @param radius - The radius of the circle.
	* @param transform - An optional `Matrix` object to apply a transformation to the circle.
	* @returns The instance of the current object for chaining.
	*/
	circle(x, y, radius, transform) {
		this.drawShape(new Circle(x, y, radius), transform);
		return this;
	}
	/**
	* Draws a polygon shape. This method allows for the creation of complex polygons by specifying a sequence of points.
	* @param points - An array of numbers, or or an array of PointData objects eg [{x,y}, {x,y}, {x,y}]
	* representing the x and y coordinates of the polygon's vertices, in sequence.
	* @param close - A boolean indicating whether to close the polygon path. True by default.
	* @param transform - An optional `Matrix` object to apply a transformation to the polygon.
	* @returns The instance of the current object for chaining.
	*/
	poly(points, close, transform) {
		const polygon = new Polygon(points);
		polygon.closePath = close;
		this.drawShape(polygon, transform);
		return this;
	}
	/**
	* Draws a regular polygon with a specified number of sides. All sides and angles are equal.
	* @param x - The x-coordinate of the center of the polygon.
	* @param y - The y-coordinate of the center of the polygon.
	* @param radius - The radius of the circumscribed circle of the polygon.
	* @param sides - The number of sides of the polygon. Must be 3 or more.
	* @param rotation - The rotation angle of the polygon, in radians. Zero by default.
	* @param transform - An optional `Matrix` object to apply a transformation to the polygon.
	* @returns The instance of the current object for chaining.
	*/
	regularPoly(x, y, radius, sides, rotation = 0, transform) {
		sides = Math.max(sides | 0, 3);
		const startAngle = -1 * Math.PI / 2 + rotation;
		const delta = Math.PI * 2 / sides;
		const polygon = [];
		for (let i = 0; i < sides; i++) {
			const angle = startAngle - i * delta;
			polygon.push(x + radius * Math.cos(angle), y + radius * Math.sin(angle));
		}
		this.poly(polygon, true, transform);
		return this;
	}
	/**
	* Draws a polygon with rounded corners.
	* Similar to `regularPoly` but with the ability to round the corners of the polygon.
	* @param x - The x-coordinate of the center of the polygon.
	* @param y - The y-coordinate of the center of the polygon.
	* @param radius - The radius of the circumscribed circle of the polygon.
	* @param sides - The number of sides of the polygon. Must be 3 or more.
	* @param corner - The radius of the rounding of the corners.
	* @param rotation - The rotation angle of the polygon, in radians. Zero by default.
	* @param smoothness - Optional parameter to adjust the smoothness of the rounding.
	* @returns The instance of the current object for chaining.
	*/
	roundPoly(x, y, radius, sides, corner, rotation = 0, smoothness) {
		sides = Math.max(sides | 0, 3);
		if (corner <= 0) return this.regularPoly(x, y, radius, sides, rotation);
		const sideLength = radius * Math.sin(Math.PI / sides) - .001;
		corner = Math.min(corner, sideLength);
		const startAngle = -1 * Math.PI / 2 + rotation;
		const delta = Math.PI * 2 / sides;
		const internalAngle = (sides - 2) * Math.PI / sides / 2;
		for (let i = 0; i < sides; i++) {
			const angle = i * delta + startAngle;
			const x0 = x + radius * Math.cos(angle);
			const y0 = y + radius * Math.sin(angle);
			const a1 = angle + Math.PI + internalAngle;
			const a2 = angle - Math.PI - internalAngle;
			const x1 = x0 + corner * Math.cos(a1);
			const y1 = y0 + corner * Math.sin(a1);
			const x3 = x0 + corner * Math.cos(a2);
			const y3 = y0 + corner * Math.sin(a2);
			if (i === 0) this.moveTo(x1, y1);
			else this.lineTo(x1, y1);
			this.quadraticCurveTo(x0, y0, x3, y3, smoothness);
		}
		return this.closePath();
	}
	/**
	* Draws a shape with rounded corners. This function supports custom radius for each corner of the shape.
	* Optionally, corners can be rounded using a quadratic curve instead of an arc, providing a different aesthetic.
	* @param points - An array of `RoundedPoint` representing the corners of the shape to draw.
	* A minimum of 3 points is required.
	* @param radius - The default radius for the corners.
	* This radius is applied to all corners unless overridden in `points`.
	* @param useQuadratic - If set to true, rounded corners are drawn using a quadraticCurve
	*  method instead of an arc method. Defaults to false.
	* @param smoothness - Specifies the smoothness of the curve when `useQuadratic` is true.
	* Higher values make the curve smoother.
	* @returns The instance of the current object for chaining.
	*/
	roundShape(points, radius, useQuadratic = false, smoothness) {
		if (points.length < 3) return this;
		if (useQuadratic) roundedShapeQuadraticCurve(this, points, radius, smoothness);
		else roundedShapeArc(this, points, radius);
		return this.closePath();
	}
	/**
	* Draw Rectangle with fillet corners. This is much like rounded rectangle
	* however it support negative numbers as well for the corner radius.
	* @param x - Upper left corner of rect
	* @param y - Upper right corner of rect
	* @param width - Width of rect
	* @param height - Height of rect
	* @param fillet - accept negative or positive values
	*/
	filletRect(x, y, width, height, fillet) {
		if (fillet === 0) return this.rect(x, y, width, height);
		const maxFillet = Math.min(width, height) / 2;
		const inset = Math.min(maxFillet, Math.max(-maxFillet, fillet));
		const right = x + width;
		const bottom = y + height;
		const dir = inset < 0 ? -inset : 0;
		const size = Math.abs(inset);
		return this.moveTo(x, y + size).arcTo(x + dir, y + dir, x + size, y, size).lineTo(right - size, y).arcTo(right - dir, y + dir, right, y + size, size).lineTo(right, bottom - size).arcTo(right - dir, bottom - dir, x + width - size, bottom, size).lineTo(x + size, bottom).arcTo(x + dir, bottom - dir, x, bottom - size, size).closePath();
	}
	/**
	* Draw Rectangle with chamfer corners. These are angled corners.
	* @param x - Upper left corner of rect
	* @param y - Upper right corner of rect
	* @param width - Width of rect
	* @param height - Height of rect
	* @param chamfer - non-zero real number, size of corner cutout
	* @param transform
	*/
	chamferRect(x, y, width, height, chamfer, transform) {
		if (chamfer <= 0) return this.rect(x, y, width, height);
		const inset = Math.min(chamfer, Math.min(width, height) / 2);
		const right = x + width;
		const bottom = y + height;
		const points = [
			x + inset,
			y,
			right - inset,
			y,
			right,
			y + inset,
			right,
			bottom - inset,
			right - inset,
			bottom,
			x + inset,
			bottom,
			x,
			bottom - inset,
			x,
			y + inset
		];
		for (let i = points.length - 1; i >= 2; i -= 2) if (points[i] === points[i - 2] && points[i - 1] === points[i - 3]) points.splice(i - 1, 2);
		return this.poly(points, true, transform);
	}
	/**
	* Draws an ellipse at the specified location and with the given x and y radii.
	* An optional transformation can be applied, allowing for rotation, scaling, and translation.
	* @param x - The x-coordinate of the center of the ellipse.
	* @param y - The y-coordinate of the center of the ellipse.
	* @param radiusX - The horizontal radius of the ellipse.
	* @param radiusY - The vertical radius of the ellipse.
	* @param transform - An optional `Matrix` object to apply a transformation to the ellipse. This can include rotations.
	* @returns The instance of the current object for chaining.
	*/
	ellipse(x, y, radiusX, radiusY, transform) {
		this.drawShape(new Ellipse(x, y, radiusX, radiusY), transform);
		return this;
	}
	/**
	* Draws a rectangle with rounded corners.
	* The corner radius can be specified to determine how rounded the corners should be.
	* An optional transformation can be applied, which allows for rotation, scaling, and translation of the rectangle.
	* @param x - The x-coordinate of the top-left corner of the rectangle.
	* @param y - The y-coordinate of the top-left corner of the rectangle.
	* @param w - The width of the rectangle.
	* @param h - The height of the rectangle.
	* @param radius - The radius of the rectangle's corners. If not specified, corners will be sharp.
	* @param transform - An optional `Matrix` object to apply a transformation to the rectangle.
	* @returns The instance of the current object for chaining.
	*/
	roundRect(x, y, w, h, radius, transform) {
		this.drawShape(new RoundedRectangle(x, y, w, h, radius), transform);
		return this;
	}
	/**
	* Draws a given shape on the canvas.
	* This is a generic method that can draw any type of shape specified by the `ShapePrimitive` parameter.
	* An optional transformation matrix can be applied to the shape, allowing for complex transformations.
	* @param shape - The shape to draw, defined as a `ShapePrimitive` object.
	* @param matrix - An optional `Matrix` for transforming the shape. This can include rotations,
	* scaling, and translations.
	* @returns The instance of the current object for chaining.
	*/
	drawShape(shape, matrix) {
		this.endPoly();
		this.shapePrimitives.push({
			shape,
			transform: matrix
		});
		return this;
	}
	/**
	* Starts a new polygon path from the specified starting point.
	* This method initializes a new polygon or ends the current one if it exists.
	* @param x - The x-coordinate of the starting point of the new polygon.
	* @param y - The y-coordinate of the starting point of the new polygon.
	* @returns The instance of the current object for chaining.
	*/
	startPoly(x, y) {
		let currentPoly = this._currentPoly;
		if (currentPoly) this.endPoly();
		currentPoly = new Polygon();
		currentPoly.points.push(x, y);
		this._currentPoly = currentPoly;
		return this;
	}
	/**
	* Ends the current polygon path. If `closePath` is set to true,
	* the path is closed by connecting the last point to the first one.
	* This method finalizes the current polygon and prepares it for drawing or adding to the shape primitives.
	* @param closePath - A boolean indicating whether to close the polygon by connecting the last point
	*  back to the starting point. False by default.
	* @returns The instance of the current object for chaining.
	*/
	endPoly(closePath = false) {
		const shape = this._currentPoly;
		if (shape && shape.points.length > 2) {
			shape.closePath = closePath;
			this.shapePrimitives.push({ shape });
		}
		this._currentPoly = null;
		return this;
	}
	_ensurePoly(start = true) {
		if (this._currentPoly) return;
		this._currentPoly = new Polygon();
		if (start) {
			const lastShape = this.shapePrimitives[this.shapePrimitives.length - 1];
			if (lastShape) {
				let lx = lastShape.shape.x;
				let ly = lastShape.shape.y;
				if (lastShape.transform && !lastShape.transform.isIdentity()) {
					const t = lastShape.transform;
					const tempX = lx;
					lx = t.a * lx + t.c * ly + t.tx;
					ly = t.b * tempX + t.d * ly + t.ty;
				}
				this._currentPoly.points.push(lx, ly);
			} else this._currentPoly.points.push(0, 0);
		}
	}
	/** Builds the path. */
	buildPath() {
		const path = this._graphicsPath2D;
		this.shapePrimitives.length = 0;
		this._currentPoly = null;
		for (let i = 0; i < path.instructions.length; i++) {
			const instruction = path.instructions[i];
			this[instruction.action](...instruction.data);
		}
		this.finish();
	}
	/** Gets the bounds of the path. */
	get bounds() {
		const bounds = this._bounds;
		bounds.clear();
		const shapePrimitives = this.shapePrimitives;
		for (let i = 0; i < shapePrimitives.length; i++) {
			const shapePrimitive = shapePrimitives[i];
			const boundsRect = shapePrimitive.shape.getBounds(tempRectangle);
			if (shapePrimitive.transform) bounds.addRect(boundsRect, shapePrimitive.transform);
			else bounds.addRect(boundsRect);
		}
		return bounds;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/path/GraphicsPath.mjs
var GraphicsPath = class GraphicsPath {
	/**
	* Creates a `GraphicsPath` instance optionally from an SVG path string or an array of `PathInstruction`.
	* @param instructions - An SVG path string or an array of `PathInstruction` objects.
	* @param signed
	*/
	constructor(instructions, signed = false) {
		this.instructions = [];
		/** unique id for this graphics path */
		this.uid = uid("graphicsPath");
		this._dirty = true;
		this.checkForHoles = signed;
		if (typeof instructions === "string") parseSVGPath(instructions, this);
		else this.instructions = instructions?.slice() ?? [];
	}
	/**
	* Provides access to the internal shape path, ensuring it is up-to-date with the current instructions.
	* @returns The `ShapePath` instance associated with this `GraphicsPath`.
	*/
	get shapePath() {
		if (!this._shapePath) this._shapePath = new ShapePath(this);
		if (this._dirty) {
			this._dirty = false;
			this._shapePath.buildPath();
		}
		return this._shapePath;
	}
	/**
	* Adds another `GraphicsPath` to this path, optionally applying a transformation.
	* @param path - The `GraphicsPath` to add.
	* @param transform - An optional transformation to apply to the added path.
	* @returns The instance of the current object for chaining.
	*/
	addPath(path, transform) {
		path = path.clone();
		this.instructions.push({
			action: "addPath",
			data: [path, transform]
		});
		this._dirty = true;
		return this;
	}
	arc(...args) {
		this.instructions.push({
			action: "arc",
			data: args
		});
		this._dirty = true;
		return this;
	}
	arcTo(...args) {
		this.instructions.push({
			action: "arcTo",
			data: args
		});
		this._dirty = true;
		return this;
	}
	arcToSvg(...args) {
		this.instructions.push({
			action: "arcToSvg",
			data: args
		});
		this._dirty = true;
		return this;
	}
	bezierCurveTo(...args) {
		this.instructions.push({
			action: "bezierCurveTo",
			data: args
		});
		this._dirty = true;
		return this;
	}
	/**
	* Adds a cubic Bezier curve to the path.
	* It requires two points: the second control point and the end point. The first control point is assumed to be
	* The starting point is the last point in the current path.
	* @param cp2x - The x-coordinate of the second control point.
	* @param cp2y - The y-coordinate of the second control point.
	* @param x - The x-coordinate of the end point.
	* @param y - The y-coordinate of the end point.
	* @param smoothness - Optional parameter to adjust the smoothness of the curve.
	* @returns The instance of the current object for chaining.
	*/
	bezierCurveToShort(cp2x, cp2y, x, y, smoothness) {
		const last = this.instructions[this.instructions.length - 1];
		const lastPoint = this.getLastPoint(Point.shared);
		let cp1x = 0;
		let cp1y = 0;
		if (!last || last.action !== "bezierCurveTo") {
			cp1x = lastPoint.x;
			cp1y = lastPoint.y;
		} else {
			cp1x = last.data[2];
			cp1y = last.data[3];
			const currentX = lastPoint.x;
			const currentY = lastPoint.y;
			cp1x = currentX + (currentX - cp1x);
			cp1y = currentY + (currentY - cp1y);
		}
		this.instructions.push({
			action: "bezierCurveTo",
			data: [
				cp1x,
				cp1y,
				cp2x,
				cp2y,
				x,
				y,
				smoothness
			]
		});
		this._dirty = true;
		return this;
	}
	/**
	* Closes the current path by drawing a straight line back to the start.
	* If the shape is already closed or there are no points in the path, this method does nothing.
	* @returns The instance of the current object for chaining.
	*/
	closePath() {
		this.instructions.push({
			action: "closePath",
			data: []
		});
		this._dirty = true;
		return this;
	}
	ellipse(...args) {
		this.instructions.push({
			action: "ellipse",
			data: args
		});
		this._dirty = true;
		return this;
	}
	lineTo(...args) {
		this.instructions.push({
			action: "lineTo",
			data: args
		});
		this._dirty = true;
		return this;
	}
	moveTo(...args) {
		this.instructions.push({
			action: "moveTo",
			data: args
		});
		return this;
	}
	quadraticCurveTo(...args) {
		this.instructions.push({
			action: "quadraticCurveTo",
			data: args
		});
		this._dirty = true;
		return this;
	}
	/**
	* Adds a quadratic curve to the path. It uses the previous point as the control point.
	* @param x - The x-coordinate of the end point.
	* @param y - The y-coordinate of the end point.
	* @param smoothness - Optional parameter to adjust the smoothness of the curve.
	* @returns The instance of the current object for chaining.
	*/
	quadraticCurveToShort(x, y, smoothness) {
		const last = this.instructions[this.instructions.length - 1];
		const lastPoint = this.getLastPoint(Point.shared);
		let cpx1 = 0;
		let cpy1 = 0;
		if (!last || last.action !== "quadraticCurveTo") {
			cpx1 = lastPoint.x;
			cpy1 = lastPoint.y;
		} else {
			cpx1 = last.data[0];
			cpy1 = last.data[1];
			const currentX = lastPoint.x;
			const currentY = lastPoint.y;
			cpx1 = currentX + (currentX - cpx1);
			cpy1 = currentY + (currentY - cpy1);
		}
		this.instructions.push({
			action: "quadraticCurveTo",
			data: [
				cpx1,
				cpy1,
				x,
				y,
				smoothness
			]
		});
		this._dirty = true;
		return this;
	}
	/**
	* Draws a rectangle shape. This method adds a new rectangle path to the current drawing.
	* @param x - The x-coordinate of the top-left corner of the rectangle.
	* @param y - The y-coordinate of the top-left corner of the rectangle.
	* @param w - The width of the rectangle.
	* @param h - The height of the rectangle.
	* @param transform - An optional `Matrix` object to apply a transformation to the rectangle.
	* @returns The instance of the current object for chaining.
	*/
	rect(x, y, w, h, transform) {
		this.instructions.push({
			action: "rect",
			data: [
				x,
				y,
				w,
				h,
				transform
			]
		});
		this._dirty = true;
		return this;
	}
	/**
	* Draws a circle shape. This method adds a new circle path to the current drawing.
	* @param x - The x-coordinate of the center of the circle.
	* @param y - The y-coordinate of the center of the circle.
	* @param radius - The radius of the circle.
	* @param transform - An optional `Matrix` object to apply a transformation to the circle.
	* @returns The instance of the current object for chaining.
	*/
	circle(x, y, radius, transform) {
		this.instructions.push({
			action: "circle",
			data: [
				x,
				y,
				radius,
				transform
			]
		});
		this._dirty = true;
		return this;
	}
	roundRect(...args) {
		this.instructions.push({
			action: "roundRect",
			data: args
		});
		this._dirty = true;
		return this;
	}
	poly(...args) {
		this.instructions.push({
			action: "poly",
			data: args
		});
		this._dirty = true;
		return this;
	}
	regularPoly(...args) {
		this.instructions.push({
			action: "regularPoly",
			data: args
		});
		this._dirty = true;
		return this;
	}
	roundPoly(...args) {
		this.instructions.push({
			action: "roundPoly",
			data: args
		});
		this._dirty = true;
		return this;
	}
	roundShape(...args) {
		this.instructions.push({
			action: "roundShape",
			data: args
		});
		this._dirty = true;
		return this;
	}
	filletRect(...args) {
		this.instructions.push({
			action: "filletRect",
			data: args
		});
		this._dirty = true;
		return this;
	}
	chamferRect(...args) {
		this.instructions.push({
			action: "chamferRect",
			data: args
		});
		this._dirty = true;
		return this;
	}
	/**
	* Draws a star shape centered at a specified location. This method allows for the creation
	*  of stars with a variable number of points, outer radius, optional inner radius, and rotation.
	* The star is drawn as a closed polygon with alternating outer and inner vertices to create the star's points.
	* An optional transformation can be applied to scale, rotate, or translate the star as needed.
	* @param x - The x-coordinate of the center of the star.
	* @param y - The y-coordinate of the center of the star.
	* @param points - The number of points of the star.
	* @param radius - The outer radius of the star (distance from the center to the outer points).
	* @param innerRadius - Optional. The inner radius of the star
	* (distance from the center to the inner points between the outer points).
	* If not provided, defaults to half of the `radius`.
	* @param rotation - Optional. The rotation of the star in radians, where 0 is aligned with the y-axis.
	* Defaults to 0, meaning one point is directly upward.
	* @param transform - An optional `Matrix` object to apply a transformation to the star.
	* This can include rotations, scaling, and translations.
	* @returns The instance of the current object for chaining further drawing commands.
	*/
	star(x, y, points, radius, innerRadius, rotation, transform) {
		innerRadius || (innerRadius = radius / 2);
		const startAngle = -1 * Math.PI / 2 + rotation;
		const len = points * 2;
		const delta = Math.PI * 2 / len;
		const polygon = [];
		for (let i = 0; i < len; i++) {
			const r = i % 2 ? innerRadius : radius;
			const angle = i * delta + startAngle;
			polygon.push(x + r * Math.cos(angle), y + r * Math.sin(angle));
		}
		this.poly(polygon, true, transform);
		return this;
	}
	/**
	* Creates a copy of the current `GraphicsPath` instance. This method supports both shallow and deep cloning.
	* A shallow clone copies the reference of the instructions array, while a deep clone creates a new array and
	* copies each instruction individually, ensuring that modifications to the instructions of the cloned `GraphicsPath`
	* do not affect the original `GraphicsPath` and vice versa.
	* @param deep - A boolean flag indicating whether the clone should be deep.
	* @returns A new `GraphicsPath` instance that is a clone of the current instance.
	*/
	clone(deep = false) {
		const newGraphicsPath2D = new GraphicsPath();
		newGraphicsPath2D.checkForHoles = this.checkForHoles;
		if (!deep) newGraphicsPath2D.instructions = this.instructions.slice();
		else for (let i = 0; i < this.instructions.length; i++) {
			const instruction = this.instructions[i];
			newGraphicsPath2D.instructions.push({
				action: instruction.action,
				data: instruction.data.slice()
			});
		}
		return newGraphicsPath2D;
	}
	clear() {
		this.instructions.length = 0;
		this._dirty = true;
		return this;
	}
	/**
	* Applies a transformation matrix to all drawing instructions within the `GraphicsPath`.
	* This method enables the modification of the path's geometry according to the provided
	* transformation matrix, which can include translations, rotations, scaling, and skewing.
	*
	* Each drawing instruction in the path is updated to reflect the transformation,
	* ensuring the visual representation of the path is consistent with the applied matrix.
	*
	* Note: The transformation is applied directly to the coordinates and control points of the drawing instructions,
	* not to the path as a whole. This means the transformation's effects are baked into the individual instructions,
	* allowing for fine-grained control over the path's appearance.
	* @param matrix - A `Matrix` object representing the transformation to apply.
	* @returns The instance of the current object for chaining further operations.
	*/
	transform(matrix) {
		if (matrix.isIdentity()) return this;
		const a = matrix.a;
		const b = matrix.b;
		const c = matrix.c;
		const d = matrix.d;
		const tx = matrix.tx;
		const ty = matrix.ty;
		let x = 0;
		let y = 0;
		let cpx1 = 0;
		let cpy1 = 0;
		let cpx2 = 0;
		let cpy2 = 0;
		let rx = 0;
		let ry = 0;
		for (let i = 0; i < this.instructions.length; i++) {
			const instruction = this.instructions[i];
			const data = instruction.data;
			switch (instruction.action) {
				case "moveTo":
				case "lineTo":
					x = data[0];
					y = data[1];
					data[0] = a * x + c * y + tx;
					data[1] = b * x + d * y + ty;
					break;
				case "bezierCurveTo":
					cpx1 = data[0];
					cpy1 = data[1];
					cpx2 = data[2];
					cpy2 = data[3];
					x = data[4];
					y = data[5];
					data[0] = a * cpx1 + c * cpy1 + tx;
					data[1] = b * cpx1 + d * cpy1 + ty;
					data[2] = a * cpx2 + c * cpy2 + tx;
					data[3] = b * cpx2 + d * cpy2 + ty;
					data[4] = a * x + c * y + tx;
					data[5] = b * x + d * y + ty;
					break;
				case "quadraticCurveTo":
					cpx1 = data[0];
					cpy1 = data[1];
					x = data[2];
					y = data[3];
					data[0] = a * cpx1 + c * cpy1 + tx;
					data[1] = b * cpx1 + d * cpy1 + ty;
					data[2] = a * x + c * y + tx;
					data[3] = b * x + d * y + ty;
					break;
				case "arcToSvg":
					x = data[5];
					y = data[6];
					rx = data[0];
					ry = data[1];
					data[0] = a * rx + c * ry;
					data[1] = b * rx + d * ry;
					data[5] = a * x + c * y + tx;
					data[6] = b * x + d * y + ty;
					break;
				case "circle":
					data[4] = adjustTransform(data[3], matrix);
					break;
				case "rect":
					data[4] = adjustTransform(data[4], matrix);
					break;
				case "ellipse":
					data[8] = adjustTransform(data[8], matrix);
					break;
				case "roundRect":
					data[5] = adjustTransform(data[5], matrix);
					break;
				case "addPath":
					data[0].transform(matrix);
					break;
				case "poly":
					data[2] = adjustTransform(data[2], matrix);
					break;
				case "regularPoly":
				case "chamferRect":
					data[5] = adjustTransform(data[5], matrix);
					break;
				case "closePath": break;
				default: warn("unknown transform action", instruction.action);
			}
		}
		this._dirty = true;
		return this;
	}
	get bounds() {
		return this.shapePath.bounds;
	}
	/**
	* Retrieves the last point from the current drawing instructions in the `GraphicsPath`.
	* This method is useful for operations that depend on the path's current endpoint,
	* such as connecting subsequent shapes or paths. It supports various drawing instructions,
	* ensuring the last point's position is accurately determined regardless of the path's complexity.
	*
	* If the last instruction is a `closePath`, the method iterates backward through the instructions
	*  until it finds an actionable instruction that defines a point (e.g., `moveTo`, `lineTo`,
	* `quadraticCurveTo`, etc.). For compound paths added via `addPath`, it recursively retrieves
	* the last point from the nested path.
	* @param out - A `Point` object where the last point's coordinates will be stored.
	* This object is modified directly to contain the result.
	* @returns The `Point` object containing the last point's coordinates.
	*/
	getLastPoint(out) {
		let index = this.instructions.length - 1;
		let lastInstruction = this.instructions[index];
		if (!lastInstruction) {
			out.x = 0;
			out.y = 0;
			return out;
		}
		while (lastInstruction.action === "closePath") {
			index--;
			if (index < 0) {
				out.x = 0;
				out.y = 0;
				return out;
			}
			lastInstruction = this.instructions[index];
		}
		switch (lastInstruction.action) {
			case "moveTo":
			case "lineTo":
				out.x = lastInstruction.data[0];
				out.y = lastInstruction.data[1];
				break;
			case "quadraticCurveTo":
				out.x = lastInstruction.data[2];
				out.y = lastInstruction.data[3];
				break;
			case "bezierCurveTo":
				out.x = lastInstruction.data[4];
				out.y = lastInstruction.data[5];
				break;
			case "arc":
			case "arcToSvg":
				out.x = lastInstruction.data[5];
				out.y = lastInstruction.data[6];
				break;
			case "addPath": lastInstruction.data[0].getLastPoint(out);
		}
		return out;
	}
};
function adjustTransform(currentMatrix, transform) {
	if (currentMatrix) return currentMatrix.prepend(transform);
	return transform.clone();
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/svg/parseSVGFloatAttribute.mjs
function parseSVGFloatAttribute(svg, id, defaultValue) {
	const value = svg.getAttribute(id);
	return value ? Number(value) : defaultValue;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/svg/parseSVGDefinitions.mjs
function parseSVGDefinitions(svg, session) {
	const definitions = svg.querySelectorAll("defs");
	for (let i = 0; i < definitions.length; i++) {
		const definition = definitions[i];
		for (let j = 0; j < definition.children.length; j++) {
			const child = definition.children[j];
			switch (child.nodeName.toLowerCase()) {
				case "lineargradient":
					session.defs[child.id] = parseLinearGradient(child);
					break;
				case "radialgradient": session.defs[child.id] = parseRadialGradient(child);
			}
		}
	}
}
function parseGradientCoordinate(svg, id, defaultValue) {
	const value = svg.getAttribute(id);
	if (value?.trim().endsWith("%")) {
		const percentage = Number(value.trim().slice(0, -1));
		return Number.isNaN(percentage) ? defaultValue : percentage / 100;
	}
	return parseSVGFloatAttribute(svg, id, defaultValue);
}
function parseGradientTextureSpace(svg) {
	return (svg.getAttribute("gradientUnits") || "objectBoundingBox") === "objectBoundingBox" ? "local" : "global";
}
function parseGradientColorStops(svg) {
	const colorStops = [];
	for (let i = 0; i < svg.children.length; i++) {
		const stop = svg.children[i];
		const offset = parseGradientCoordinate(stop, "offset", 0);
		const color = Color.shared.setValue(stop.getAttribute("stop-color")).toNumber();
		colorStops.push({
			offset,
			color
		});
	}
	return colorStops;
}
function parseLinearGradient(child) {
	const x0 = parseGradientCoordinate(child, "x1", 0);
	const y0 = parseGradientCoordinate(child, "y1", 0);
	const x1 = parseGradientCoordinate(child, "x2", 1);
	const y1 = parseGradientCoordinate(child, "y2", 0);
	return new FillGradient({
		type: "linear",
		start: {
			x: x0,
			y: y0
		},
		end: {
			x: x1,
			y: y1
		},
		textureSpace: parseGradientTextureSpace(child),
		colorStops: parseGradientColorStops(child)
	});
}
function parseRadialGradient(child) {
	const cx = parseGradientCoordinate(child, "cx", .5);
	const cy = parseGradientCoordinate(child, "cy", .5);
	const r = parseGradientCoordinate(child, "r", .5);
	const fx = parseGradientCoordinate(child, "fx", cx);
	const fy = parseGradientCoordinate(child, "fy", cy);
	const fr = parseGradientCoordinate(child, "fr", 0);
	return new FillGradient({
		type: "radial",
		center: {
			x: fx,
			y: fy
		},
		innerRadius: fr,
		outerCenter: {
			x: cx,
			y: cy
		},
		outerRadius: r,
		textureSpace: parseGradientTextureSpace(child),
		colorStops: parseGradientColorStops(child)
	});
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/svg/utils/extractSvgUrlId.mjs
function extractSvgUrlId(url) {
	const match = url.match(/url\s*\(\s*['"]?\s*#([^'"\s)]+)\s*['"]?\s*\)/i);
	return match ? match[1] : "";
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/svg/parseSVGStyle.mjs
var styleAttributes = {
	fill: {
		type: "paint",
		default: 0
	},
	"fill-opacity": {
		type: "number",
		default: 1
	},
	stroke: {
		type: "paint",
		default: 0
	},
	"stroke-width": {
		type: "number",
		default: 1
	},
	"stroke-opacity": {
		type: "number",
		default: 1
	},
	"stroke-linecap": {
		type: "string",
		default: "butt"
	},
	"stroke-linejoin": {
		type: "string",
		default: "miter"
	},
	"stroke-miterlimit": {
		type: "number",
		default: 10
	},
	"stroke-dasharray": {
		type: "string",
		default: "none"
	},
	"stroke-dashoffset": {
		type: "number",
		default: 0
	},
	opacity: {
		type: "number",
		default: 1
	}
};
function parseSVGStyle(svg, session) {
	const style = svg.getAttribute("style");
	const strokeStyle = {};
	const fillStyle = {};
	const result = {
		strokeStyle,
		fillStyle,
		useFill: false,
		useStroke: false
	};
	for (const key in styleAttributes) {
		const attribute = svg.getAttribute(key);
		if (attribute) parseAttribute(session, result, key, attribute.trim());
	}
	if (style) {
		const styleParts = style.split(";");
		for (let i = 0; i < styleParts.length; i++) {
			const [key, value] = styleParts[i].trim().split(":");
			if (styleAttributes[key]) parseAttribute(session, result, key, value.trim());
		}
	}
	return {
		strokeStyle: result.useStroke ? strokeStyle : null,
		fillStyle: result.useFill ? fillStyle : null,
		useFill: result.useFill,
		useStroke: result.useStroke
	};
}
function parseAttribute(session, result, id, value) {
	switch (id) {
		case "stroke":
			if (value !== "none") {
				if (value.startsWith("url(")) {
					const id2 = extractSvgUrlId(value);
					result.strokeStyle.fill = session.defs[id2];
				} else result.strokeStyle.color = Color.shared.setValue(value).toNumber();
				result.useStroke = true;
			}
			break;
		case "stroke-width":
			result.strokeStyle.width = Number(value);
			break;
		case "fill":
			if (value !== "none") {
				if (value.startsWith("url(")) {
					const id2 = extractSvgUrlId(value);
					result.fillStyle.fill = session.defs[id2];
				} else result.fillStyle.color = Color.shared.setValue(value).toNumber();
				result.useFill = true;
			}
			break;
		case "fill-opacity":
			result.fillStyle.alpha = Number(value);
			break;
		case "stroke-opacity":
			result.strokeStyle.alpha = Number(value);
			break;
		case "opacity":
			result.fillStyle.alpha = Number(value);
			result.strokeStyle.alpha = Number(value);
	}
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/svg/utils/fillOperations.mjs
function checkForNestedPattern(subpathsWithArea) {
	if (subpathsWithArea.length <= 2) return true;
	const areas = subpathsWithArea.map((s) => s.area).sort((a, b) => b - a);
	const [largestArea, secondArea] = areas;
	const smallestArea = areas[areas.length - 1];
	const largestToSecondRatio = largestArea / secondArea;
	const secondToSmallestRatio = secondArea / smallestArea;
	if (largestToSecondRatio > 3 && secondToSmallestRatio < 2) return false;
	return true;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/svg/utils/pathOperations.mjs
function extractSubpaths(pathData) {
	return pathData.split(/(?=[Mm])/).filter((part) => part.trim().length > 0);
}
function calculatePathArea(pathData) {
	const coords = pathData.match(/[-+]?[0-9]*\.?[0-9]+/g);
	if (!coords || coords.length < 4) return 0;
	const numbers = coords.map(Number);
	const xs = [];
	const ys = [];
	for (let i = 0; i < numbers.length; i += 2) if (i + 1 < numbers.length) {
		xs.push(numbers[i]);
		ys.push(numbers[i + 1]);
	}
	if (xs.length === 0 || ys.length === 0) return 0;
	const minX = Math.min(...xs);
	const maxX = Math.max(...xs);
	const minY = Math.min(...ys);
	const maxY = Math.max(...ys);
	return (maxX - minX) * (maxY - minY);
}
function appendSVGPath(pathData, graphicsPath) {
	const tempPath = new GraphicsPath(pathData, false);
	for (const instruction of tempPath.instructions) graphicsPath.instructions.push(instruction);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/svg/SVGParser.mjs
function SVGParser(svg, graphicsContext) {
	if (typeof svg === "string") {
		const div = document.createElement("div");
		div.innerHTML = svg.trim();
		svg = div.querySelector("svg");
	}
	const session = {
		context: graphicsContext,
		defs: {},
		path: new GraphicsPath()
	};
	parseSVGDefinitions(svg, session);
	const children = svg.children;
	const { fillStyle, strokeStyle } = parseSVGStyle(svg, session);
	for (let i = 0; i < children.length; i++) {
		const child = children[i];
		if (child.nodeName.toLowerCase() === "defs") continue;
		renderChildren(child, session, fillStyle, strokeStyle);
	}
	return graphicsContext;
}
function renderChildren(svg, session, fillStyle, strokeStyle) {
	const children = svg.children;
	const { fillStyle: f1, strokeStyle: s1 } = parseSVGStyle(svg, session);
	if (f1 && fillStyle) fillStyle = {
		...fillStyle,
		...f1
	};
	else if (f1) fillStyle = f1;
	if (s1 && strokeStyle) strokeStyle = {
		...strokeStyle,
		...s1
	};
	else if (s1) strokeStyle = s1;
	const noStyle = !fillStyle && !strokeStyle;
	if (noStyle) fillStyle = { color: 0 };
	let x;
	let y;
	let x1;
	let y1;
	let x2;
	let y2;
	let cx;
	let cy;
	let r;
	let rx;
	let ry;
	let points;
	let pointsString;
	let d;
	let graphicsPath;
	let width;
	let height;
	switch (svg.nodeName.toLowerCase()) {
		case "path": {
			d = svg.getAttribute("d");
			const fillRule = svg.getAttribute("fill-rule");
			const subpaths = extractSubpaths(d);
			const hasExplicitEvenodd = fillRule === "evenodd";
			const hasMultipleSubpaths = subpaths.length > 1;
			if (hasExplicitEvenodd && hasMultipleSubpaths) {
				const subpathsWithArea = subpaths.map((subpath) => ({
					path: subpath,
					area: calculatePathArea(subpath)
				}));
				subpathsWithArea.sort((a, b) => b.area - a.area);
				if (subpaths.length > 3 || !checkForNestedPattern(subpathsWithArea)) for (let i = 0; i < subpathsWithArea.length; i++) {
					const subpath = subpathsWithArea[i];
					const isMainShape = i === 0;
					session.context.beginPath();
					const newPath = new GraphicsPath(void 0, true);
					appendSVGPath(subpath.path, newPath);
					session.context.path(newPath);
					if (isMainShape) {
						if (fillStyle) session.context.fill(fillStyle);
						if (strokeStyle) session.context.stroke(strokeStyle);
					} else session.context.cut();
				}
				else for (let i = 0; i < subpathsWithArea.length; i++) {
					const subpath = subpathsWithArea[i];
					const isHole = i % 2 === 1;
					session.context.beginPath();
					const newPath = new GraphicsPath(void 0, true);
					appendSVGPath(subpath.path, newPath);
					session.context.path(newPath);
					if (isHole) session.context.cut();
					else {
						if (fillStyle) session.context.fill(fillStyle);
						if (strokeStyle) session.context.stroke(strokeStyle);
					}
				}
			} else {
				graphicsPath = new GraphicsPath(d, fillRule ? fillRule === "evenodd" : true);
				session.context.path(graphicsPath);
				if (fillStyle) session.context.fill(fillStyle);
				if (strokeStyle) session.context.stroke(strokeStyle);
			}
			break;
		}
		case "circle":
			cx = parseSVGFloatAttribute(svg, "cx", 0);
			cy = parseSVGFloatAttribute(svg, "cy", 0);
			r = parseSVGFloatAttribute(svg, "r", 0);
			session.context.ellipse(cx, cy, r, r);
			if (fillStyle) session.context.fill(fillStyle);
			if (strokeStyle) session.context.stroke(strokeStyle);
			break;
		case "rect":
			x = parseSVGFloatAttribute(svg, "x", 0);
			y = parseSVGFloatAttribute(svg, "y", 0);
			width = parseSVGFloatAttribute(svg, "width", 0);
			height = parseSVGFloatAttribute(svg, "height", 0);
			rx = parseSVGFloatAttribute(svg, "rx", 0);
			ry = parseSVGFloatAttribute(svg, "ry", 0);
			if (rx || ry) session.context.roundRect(x, y, width, height, rx || ry);
			else session.context.rect(x, y, width, height);
			if (fillStyle) session.context.fill(fillStyle);
			if (strokeStyle) session.context.stroke(strokeStyle);
			break;
		case "ellipse":
			cx = parseSVGFloatAttribute(svg, "cx", 0);
			cy = parseSVGFloatAttribute(svg, "cy", 0);
			rx = parseSVGFloatAttribute(svg, "rx", 0);
			ry = parseSVGFloatAttribute(svg, "ry", 0);
			session.context.beginPath();
			session.context.ellipse(cx, cy, rx, ry);
			if (fillStyle) session.context.fill(fillStyle);
			if (strokeStyle) session.context.stroke(strokeStyle);
			break;
		case "line":
			x1 = parseSVGFloatAttribute(svg, "x1", 0);
			y1 = parseSVGFloatAttribute(svg, "y1", 0);
			x2 = parseSVGFloatAttribute(svg, "x2", 0);
			y2 = parseSVGFloatAttribute(svg, "y2", 0);
			session.context.beginPath();
			session.context.moveTo(x1, y1);
			session.context.lineTo(x2, y2);
			if (strokeStyle) session.context.stroke(strokeStyle);
			break;
		case "polygon":
			pointsString = svg.getAttribute("points");
			points = pointsString.match(/-?\d*\.?\d+(?:e[-+]?\d+)?/gi).map(Number);
			session.context.poly(points, true);
			if (fillStyle) session.context.fill(fillStyle);
			if (strokeStyle) session.context.stroke(strokeStyle);
			break;
		case "polyline":
			pointsString = svg.getAttribute("points");
			points = pointsString.match(/-?\d*\.?\d+(?:e[-+]?\d+)?/gi).map(Number);
			session.context.poly(points, false);
			if (strokeStyle) session.context.stroke(strokeStyle);
			break;
		case "g":
		case "svg": break;
		default: warn(`[SVG parser] <${svg.nodeName}> elements unsupported`);
	}
	if (noStyle) fillStyle = null;
	for (let i = 0; i < children.length; i++) renderChildren(children[i], session, fillStyle, strokeStyle);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/fill/FillPattern.mjs
function isFillPatternOptions(value) {
	return value.texture !== void 0;
}
var repetitionMap = {
	repeat: {
		addressModeU: "repeat",
		addressModeV: "repeat"
	},
	"repeat-x": {
		addressModeU: "repeat",
		addressModeV: "clamp-to-edge"
	},
	"repeat-y": {
		addressModeU: "clamp-to-edge",
		addressModeV: "repeat"
	},
	"no-repeat": {
		addressModeU: "clamp-to-edge",
		addressModeV: "clamp-to-edge"
	}
};
var FillPattern = class {
	constructor(textureOrOptions, repetition) {
		/**
		* unique id for this fill pattern
		* @internal
		*/
		this.uid = uid("fillPattern");
		/**
		* Internal tick counter to track changes in the pattern.
		* This is used to invalidate the pattern when the texture or transform changes.
		* @internal
		*/
		this._tick = 0;
		/** The transform matrix applied to the pattern */
		this.transform = new Matrix();
		const options = isFillPatternOptions(textureOrOptions) ? textureOrOptions : {
			texture: textureOrOptions,
			repetition
		};
		this.texture = options.texture;
		this.textureSpace = options.textureSpace ?? "global";
		const rep = options.repetition;
		if (rep) {
			this.texture.source.style.addressModeU = repetitionMap[rep].addressModeU;
			this.texture.source.style.addressModeV = repetitionMap[rep].addressModeV;
		}
	}
	/**
	* Sets the transform for the pattern
	* @param transform - The transform matrix to apply to the pattern.
	* If not provided, the pattern will use the default transform.
	*/
	setTransform(transform) {
		if (transform) {
			if (this.transform.equals(transform)) return;
			this.transform.copyFrom(transform);
		} else {
			if (this.transform.isIdentity()) return;
			this.transform.identity();
		}
		this._tick++;
	}
	/** Internal texture used to render the gradient */
	get texture() {
		return this._texture;
	}
	set texture(value) {
		if (this._texture === value) return;
		this._texture = value;
		this._tick++;
	}
	/**
	* Returns a unique key for this instance.
	* This key is used for caching.
	* @returns {string} Unique key for the instance
	*/
	get styleKey() {
		return `fill-pattern-${this.uid}-${this._tick}`;
	}
	/** Destroys the fill pattern, releasing resources. This will also destroy the internal texture. */
	destroy() {
		this.texture.destroy(true);
		this.texture = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/utils/convertFillInputToFillStyle.mjs
function isColorLike(value) {
	return Color.isColorLike(value);
}
function isFillPattern(value) {
	return value instanceof FillPattern;
}
function isFillGradient(value) {
	return value instanceof FillGradient;
}
function isTexture(value) {
	return value instanceof Texture;
}
function handleColorLike(fill, value, defaultStyle) {
	const temp = Color.shared.setValue(value ?? 0);
	fill.color = temp.toNumber();
	fill.alpha = temp.alpha === 1 ? defaultStyle.alpha : temp.alpha;
	fill.texture = Texture.WHITE;
	return {
		...defaultStyle,
		...fill
	};
}
function handleTexture(fill, value, defaultStyle) {
	fill.texture = value;
	return {
		...defaultStyle,
		...fill
	};
}
function handleFillPattern(fill, value, defaultStyle) {
	fill.fill = value;
	fill.color = 16777215;
	fill.texture = value.texture;
	fill.matrix = value.transform;
	fill.textureSpace = value.textureSpace;
	return {
		...defaultStyle,
		...fill
	};
}
function handleFillGradient(fill, value, defaultStyle) {
	value.buildGradient();
	fill.fill = value;
	fill.color = 16777215;
	fill.texture = value.texture;
	fill.matrix = value.transform;
	fill.textureSpace = value.textureSpace;
	return {
		...defaultStyle,
		...fill
	};
}
function handleFillObject(value, defaultStyle) {
	const style = {
		...defaultStyle,
		...value
	};
	const color = Color.shared.setValue(style.color);
	style.alpha *= color.alpha;
	style.color = color.toNumber();
	return style;
}
function toFillStyle(value, defaultStyle) {
	if (value === void 0 || value === null) return null;
	const fill = {};
	const objectStyle = value;
	if (isColorLike(value)) return handleColorLike(fill, value, defaultStyle);
	else if (isTexture(value)) return handleTexture(fill, value, defaultStyle);
	else if (isFillPattern(value)) return handleFillPattern(fill, value, defaultStyle);
	else if (isFillGradient(value)) return handleFillGradient(fill, value, defaultStyle);
	else if (objectStyle.fill && isFillPattern(objectStyle.fill)) return handleFillPattern(objectStyle, objectStyle.fill, defaultStyle);
	else if (objectStyle.fill && isFillGradient(objectStyle.fill)) return handleFillGradient(objectStyle, objectStyle.fill, defaultStyle);
	return handleFillObject(objectStyle, defaultStyle);
}
function toStrokeStyle(value, defaultStyle) {
	const { width, alignment, miterLimit, cap, join, pixelLine, ...rest } = defaultStyle;
	const fill = toFillStyle(value, rest);
	if (!fill) return null;
	return {
		width,
		alignment,
		miterLimit,
		cap,
		join,
		pixelLine,
		...fill
	};
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/utils/getMaxMiterRatio.mjs
function getMaxMiterRatio(path, miterLimit) {
	let maxRatio = 1;
	const shapePrimitives = path.shapePath.shapePrimitives;
	for (let i = 0; i < shapePrimitives.length; i++) {
		const shape = shapePrimitives[i].shape;
		if (shape.type !== "polygon") continue;
		const points = shape.points;
		const n = points.length;
		if (n < 6) continue;
		const closed = shape.closePath;
		for (let j = 0; j < n; j += 2) {
			if (!closed && (j === 0 || j === n - 2)) continue;
			const prevIdx = (j - 2 + n) % n;
			const nextIdx = (j + 2) % n;
			const x0 = points[prevIdx];
			const y0 = points[prevIdx + 1];
			const x1 = points[j];
			const y1 = points[j + 1];
			const x2 = points[nextIdx];
			const y2 = points[nextIdx + 1];
			const dx0 = x0 - x1;
			const dy0 = y0 - y1;
			const dx1 = x2 - x1;
			const dy1 = y2 - y1;
			const len0Sq = dx0 * dx0 + dy0 * dy0;
			const len1Sq = dx1 * dx1 + dy1 * dy1;
			if (len0Sq < 1e-12 || len1Sq < 1e-12) continue;
			let clampedCos = (dx0 * dx1 + dy0 * dy1) / Math.sqrt(len0Sq * len1Sq);
			if (clampedCos < -1) clampedCos = -1;
			else if (clampedCos > 1) clampedCos = 1;
			const sinHalfAngle = Math.sqrt((1 - clampedCos) * .5);
			if (sinHalfAngle < 1e-6) continue;
			const miterRatio = Math.min(1 / sinHalfAngle, miterLimit);
			if (miterRatio > maxRatio) maxRatio = miterRatio;
		}
	}
	return maxRatio;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/GraphicsContext.mjs
var tmpPoint = new Point();
var tempMatrix$2 = new Matrix();
var _GraphicsContext = class _GraphicsContext extends eventemitter3_default {
	constructor() {
		super(...arguments);
		/** @internal */
		this._gpuData = /* @__PURE__ */ Object.create(null);
		/** If set to true, the resource will be garbage collected automatically when it is not used. */
		this.autoGarbageCollect = true;
		/** @internal */
		this._gcLastUsed = -1;
		/**
		* unique id for this graphics context
		* @internal
		*/
		this.uid = uid("graphicsContext");
		/**
		* Indicates whether content is updated and have to be re-rendered.
		* @internal
		*/
		this.dirty = true;
		/** The batch mode for this graphics context. It can be 'auto', 'batch', or 'no-batch'. */
		this.batchMode = "auto";
		/** @internal */
		this.instructions = [];
		/** Whether the graphics context has been destroyed. */
		this.destroyed = false;
		this._activePath = new GraphicsPath();
		this._transform = new Matrix();
		this._fillStyle = { ..._GraphicsContext.defaultFillStyle };
		this._strokeStyle = { ..._GraphicsContext.defaultStrokeStyle };
		this._stateStack = [];
		this._tick = 0;
		this._bounds = new Bounds();
		this._boundsDirty = true;
	}
	/**
	* Creates a new GraphicsContext object that is a clone of this instance, copying all properties,
	* including the current drawing state, transformations, styles, and instructions.
	* @returns A new GraphicsContext instance with the same properties and state as this one.
	*/
	clone() {
		const clone = new _GraphicsContext();
		clone.batchMode = this.batchMode;
		clone.instructions = this.instructions.slice();
		clone._activePath = this._activePath.clone();
		clone._transform = this._transform.clone();
		clone._fillStyle = { ...this._fillStyle };
		clone._strokeStyle = { ...this._strokeStyle };
		clone._stateStack = this._stateStack.slice();
		clone._bounds = this._bounds.clone();
		clone._boundsDirty = true;
		return clone;
	}
	/**
	* The current fill style of the graphics context. This can be a color, gradient, pattern, or a more complex style defined by a FillStyle object.
	*/
	get fillStyle() {
		return this._fillStyle;
	}
	set fillStyle(value) {
		this._fillStyle = toFillStyle(value, _GraphicsContext.defaultFillStyle);
	}
	/**
	* The current stroke style of the graphics context. Similar to fill styles, stroke styles can encompass colors, gradients, patterns, or more detailed configurations via a StrokeStyle object.
	*/
	get strokeStyle() {
		return this._strokeStyle;
	}
	set strokeStyle(value) {
		this._strokeStyle = toStrokeStyle(value, _GraphicsContext.defaultStrokeStyle);
	}
	/**
	* Sets the current fill style of the graphics context. The fill style can be a color, gradient,
	* pattern, or a more complex style defined by a FillStyle object.
	* @param style - The fill style to apply. This can be a simple color, a gradient or pattern object,
	*                or a FillStyle or ConvertedFillStyle object.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	setFillStyle(style) {
		this._fillStyle = toFillStyle(style, _GraphicsContext.defaultFillStyle);
		return this;
	}
	/**
	* Sets the current stroke style of the graphics context. Similar to fill styles, stroke styles can
	* encompass colors, gradients, patterns, or more detailed configurations via a StrokeStyle object.
	* @param style - The stroke style to apply. Can be defined as a color, a gradient or pattern,
	*                or a StrokeStyle or ConvertedStrokeStyle object.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	setStrokeStyle(style) {
		this._strokeStyle = toFillStyle(style, _GraphicsContext.defaultStrokeStyle);
		return this;
	}
	texture(texture, tint, dx, dy, dw, dh) {
		this.instructions.push({
			action: "texture",
			data: {
				image: texture,
				dx: dx || 0,
				dy: dy || 0,
				dw: dw || texture.frame.width,
				dh: dh || texture.frame.height,
				transform: this._transform.clone(),
				alpha: this._fillStyle.alpha,
				style: tint || tint === 0 ? Color.shared.setValue(tint).toNumber() : 16777215
			}
		});
		this.onUpdate();
		return this;
	}
	/**
	* Resets the current path. Any previous path and its commands are discarded and a new path is
	* started. This is typically called before beginning a new shape or series of drawing commands.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	beginPath() {
		this._activePath = new GraphicsPath();
		return this;
	}
	fill(style, alpha) {
		let path;
		const lastInstruction = this.instructions[this.instructions.length - 1];
		if (this._tick === 0 && lastInstruction?.action === "stroke") path = lastInstruction.data.path;
		else path = this._activePath.clone();
		if (!path) return this;
		if (style != null) {
			if (alpha !== void 0 && typeof style === "number") {
				deprecation(v8_0_0, "GraphicsContext.fill(color, alpha) is deprecated, use GraphicsContext.fill({ color, alpha }) instead");
				style = {
					color: style,
					alpha
				};
			}
			this._fillStyle = toFillStyle(style, _GraphicsContext.defaultFillStyle);
		}
		this.instructions.push({
			action: "fill",
			data: {
				style: this.fillStyle,
				path
			}
		});
		this.onUpdate();
		this._initNextPathLocation();
		this._tick = 0;
		return this;
	}
	_initNextPathLocation() {
		const { x, y } = this._activePath.getLastPoint(Point.shared);
		this._activePath.clear();
		this._activePath.moveTo(x, y);
	}
	/**
	* Strokes the current path with the current stroke style. This method can take an optional
	* FillInput parameter to define the stroke's appearance, including its color, width, and other properties.
	* @param style - (Optional) The stroke style to apply. Can be defined as a simple color or a more complex style object. If omitted, uses the current stroke style.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	stroke(style) {
		let path;
		const lastInstruction = this.instructions[this.instructions.length - 1];
		if (this._tick === 0 && lastInstruction?.action === "fill") path = lastInstruction.data.path;
		else path = this._activePath.clone();
		if (!path) return this;
		if (style != null) this._strokeStyle = toStrokeStyle(style, _GraphicsContext.defaultStrokeStyle);
		this.instructions.push({
			action: "stroke",
			data: {
				style: this.strokeStyle,
				path
			}
		});
		this.onUpdate();
		this._initNextPathLocation();
		this._tick = 0;
		return this;
	}
	/**
	* Applies a cutout to the last drawn shape. This is used to create holes or complex shapes by
	* subtracting a path from the previously drawn path. If a hole is not completely in a shape, it will
	* fail to cut correctly!
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	cut() {
		for (let i = 0; i < 2; i++) {
			const lastInstruction = this.instructions[this.instructions.length - 1 - i];
			const holePath = this._activePath.clone();
			if (lastInstruction) {
				if (lastInstruction.action === "stroke" || lastInstruction.action === "fill") {
					if (lastInstruction.data.hole) lastInstruction.data.hole.addPath(holePath);
					else {
						lastInstruction.data.hole = holePath;
						break;
					}
				}
			}
		}
		this._initNextPathLocation();
		return this;
	}
	/**
	* Adds an arc to the current path, which is centered at (x, y) with the specified radius,
	* starting and ending angles, and direction.
	* @param x - The x-coordinate of the arc's center.
	* @param y - The y-coordinate of the arc's center.
	* @param radius - The arc's radius.
	* @param startAngle - The starting angle, in radians.
	* @param endAngle - The ending angle, in radians.
	* @param counterclockwise - (Optional) Specifies whether the arc is drawn counterclockwise (true) or clockwise (false). Defaults to false.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	arc(x, y, radius, startAngle, endAngle, counterclockwise) {
		this._tick++;
		const t = this._transform;
		this._activePath.arc(t.a * x + t.c * y + t.tx, t.b * x + t.d * y + t.ty, radius, startAngle, endAngle, counterclockwise);
		return this;
	}
	/**
	* Adds an arc to the current path with the given control points and radius, connected to the previous point
	* by a straight line if necessary.
	* @param x1 - The x-coordinate of the first control point.
	* @param y1 - The y-coordinate of the first control point.
	* @param x2 - The x-coordinate of the second control point.
	* @param y2 - The y-coordinate of the second control point.
	* @param radius - The arc's radius.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	arcTo(x1, y1, x2, y2, radius) {
		this._tick++;
		const t = this._transform;
		this._activePath.arcTo(t.a * x1 + t.c * y1 + t.tx, t.b * x1 + t.d * y1 + t.ty, t.a * x2 + t.c * y2 + t.tx, t.b * x2 + t.d * y2 + t.ty, radius);
		return this;
	}
	/**
	* Adds an SVG-style arc to the path, allowing for elliptical arcs based on the SVG spec.
	* @param rx - The x-radius of the ellipse.
	* @param ry - The y-radius of the ellipse.
	* @param xAxisRotation - The rotation of the ellipse's x-axis relative
	* to the x-axis of the coordinate system, in degrees.
	* @param largeArcFlag - Determines if the arc should be greater than or less than 180 degrees.
	* @param sweepFlag - Determines if the arc should be swept in a positive angle direction.
	* @param x - The x-coordinate of the arc's end point.
	* @param y - The y-coordinate of the arc's end point.
	* @returns The instance of the current object for chaining.
	*/
	arcToSvg(rx, ry, xAxisRotation, largeArcFlag, sweepFlag, x, y) {
		this._tick++;
		const t = this._transform;
		this._activePath.arcToSvg(rx, ry, xAxisRotation, largeArcFlag, sweepFlag, t.a * x + t.c * y + t.tx, t.b * x + t.d * y + t.ty);
		return this;
	}
	/**
	* Adds a cubic Bezier curve to the path.
	* It requires three points: the first two are control points and the third one is the end point.
	* The starting point is the last point in the current path.
	* @param cp1x - The x-coordinate of the first control point.
	* @param cp1y - The y-coordinate of the first control point.
	* @param cp2x - The x-coordinate of the second control point.
	* @param cp2y - The y-coordinate of the second control point.
	* @param x - The x-coordinate of the end point.
	* @param y - The y-coordinate of the end point.
	* @param smoothness - Optional parameter to adjust the smoothness of the curve.
	* @returns The instance of the current object for chaining.
	*/
	bezierCurveTo(cp1x, cp1y, cp2x, cp2y, x, y, smoothness) {
		this._tick++;
		const t = this._transform;
		this._activePath.bezierCurveTo(t.a * cp1x + t.c * cp1y + t.tx, t.b * cp1x + t.d * cp1y + t.ty, t.a * cp2x + t.c * cp2y + t.tx, t.b * cp2x + t.d * cp2y + t.ty, t.a * x + t.c * y + t.tx, t.b * x + t.d * y + t.ty, smoothness);
		return this;
	}
	/**
	* Closes the current path by drawing a straight line back to the start.
	* If the shape is already closed or there are no points in the path, this method does nothing.
	* @returns The instance of the current object for chaining.
	*/
	closePath() {
		this._tick++;
		this._activePath?.closePath();
		return this;
	}
	/**
	* Draws an ellipse at the specified location and with the given x and y radii.
	* An optional transformation can be applied, allowing for rotation, scaling, and translation.
	* @param x - The x-coordinate of the center of the ellipse.
	* @param y - The y-coordinate of the center of the ellipse.
	* @param radiusX - The horizontal radius of the ellipse.
	* @param radiusY - The vertical radius of the ellipse.
	* @returns The instance of the current object for chaining.
	*/
	ellipse(x, y, radiusX, radiusY) {
		this._tick++;
		this._activePath.ellipse(x, y, radiusX, radiusY, this._transform.clone());
		return this;
	}
	/**
	* Draws a circle shape. This method adds a new circle path to the current drawing.
	* @param x - The x-coordinate of the center of the circle.
	* @param y - The y-coordinate of the center of the circle.
	* @param radius - The radius of the circle.
	* @returns The instance of the current object for chaining.
	*/
	circle(x, y, radius) {
		this._tick++;
		this._activePath.circle(x, y, radius, this._transform.clone());
		return this;
	}
	/**
	* Adds another `GraphicsPath` to this path, optionally applying a transformation.
	* @param path - The `GraphicsPath` to add.
	* @returns The instance of the current object for chaining.
	*/
	path(path) {
		this._tick++;
		this._activePath.addPath(path, this._transform.clone());
		return this;
	}
	/**
	* Connects the current point to a new point with a straight line. This method updates the current path.
	* @param x - The x-coordinate of the new point to connect to.
	* @param y - The y-coordinate of the new point to connect to.
	* @returns The instance of the current object for chaining.
	*/
	lineTo(x, y) {
		this._tick++;
		const t = this._transform;
		this._activePath.lineTo(t.a * x + t.c * y + t.tx, t.b * x + t.d * y + t.ty);
		return this;
	}
	/**
	* Sets the starting point for a new sub-path. Any subsequent drawing commands are considered part of this path.
	* @param x - The x-coordinate for the starting point.
	* @param y - The y-coordinate for the starting point.
	* @returns The instance of the current object for chaining.
	*/
	moveTo(x, y) {
		this._tick++;
		const t = this._transform;
		const instructions = this._activePath.instructions;
		const transformedX = t.a * x + t.c * y + t.tx;
		const transformedY = t.b * x + t.d * y + t.ty;
		if (instructions.length === 1 && instructions[0].action === "moveTo") {
			instructions[0].data[0] = transformedX;
			instructions[0].data[1] = transformedY;
			return this;
		}
		this._activePath.moveTo(transformedX, transformedY);
		return this;
	}
	/**
	* Adds a quadratic curve to the path. It requires two points: the control point and the end point.
	* The starting point is the last point in the current path.
	* @param cpx - The x-coordinate of the control point.
	* @param cpy - The y-coordinate of the control point.
	* @param x - The x-coordinate of the end point.
	* @param y - The y-coordinate of the end point.
	* @param smoothness - Optional parameter to adjust the smoothness of the curve.
	* @returns The instance of the current object for chaining.
	*/
	quadraticCurveTo(cpx, cpy, x, y, smoothness) {
		this._tick++;
		const t = this._transform;
		this._activePath.quadraticCurveTo(t.a * cpx + t.c * cpy + t.tx, t.b * cpx + t.d * cpy + t.ty, t.a * x + t.c * y + t.tx, t.b * x + t.d * y + t.ty, smoothness);
		return this;
	}
	/**
	* Draws a rectangle shape. This method adds a new rectangle path to the current drawing.
	* @param x - The x-coordinate of the top-left corner of the rectangle.
	* @param y - The y-coordinate of the top-left corner of the rectangle.
	* @param w - The width of the rectangle.
	* @param h - The height of the rectangle.
	* @returns The instance of the current object for chaining.
	*/
	rect(x, y, w, h) {
		this._tick++;
		this._activePath.rect(x, y, w, h, this._transform.clone());
		return this;
	}
	/**
	* Draws a rectangle with rounded corners.
	* The corner radius can be specified to determine how rounded the corners should be.
	* An optional transformation can be applied, which allows for rotation, scaling, and translation of the rectangle.
	* @param x - The x-coordinate of the top-left corner of the rectangle.
	* @param y - The y-coordinate of the top-left corner of the rectangle.
	* @param w - The width of the rectangle.
	* @param h - The height of the rectangle.
	* @param radius - The radius of the rectangle's corners. If not specified, corners will be sharp.
	* @returns The instance of the current object for chaining.
	*/
	roundRect(x, y, w, h, radius) {
		this._tick++;
		this._activePath.roundRect(x, y, w, h, radius, this._transform.clone());
		return this;
	}
	/**
	* Draws a polygon shape by specifying a sequence of points. This method allows for the creation of complex polygons,
	* which can be both open and closed. An optional transformation can be applied, enabling the polygon to be scaled,
	* rotated, or translated as needed.
	* @param points - An array of numbers, or an array of PointData objects eg [{x,y}, {x,y}, {x,y}]
	* representing the x and y coordinates, of the polygon's vertices, in sequence.
	* @param close - A boolean indicating whether to close the polygon path. True by default.
	*/
	poly(points, close) {
		this._tick++;
		this._activePath.poly(points, close, this._transform.clone());
		return this;
	}
	/**
	* Draws a regular polygon with a specified number of sides. All sides and angles are equal.
	* @param x - The x-coordinate of the center of the polygon.
	* @param y - The y-coordinate of the center of the polygon.
	* @param radius - The radius of the circumscribed circle of the polygon.
	* @param sides - The number of sides of the polygon. Must be 3 or more.
	* @param rotation - The rotation angle of the polygon, in radians. Zero by default.
	* @param transform - An optional `Matrix` object to apply a transformation to the polygon.
	* @returns The instance of the current object for chaining.
	*/
	regularPoly(x, y, radius, sides, rotation = 0, transform) {
		this._tick++;
		this._activePath.regularPoly(x, y, radius, sides, rotation, transform);
		return this;
	}
	/**
	* Draws a polygon with rounded corners.
	* Similar to `regularPoly` but with the ability to round the corners of the polygon.
	* @param x - The x-coordinate of the center of the polygon.
	* @param y - The y-coordinate of the center of the polygon.
	* @param radius - The radius of the circumscribed circle of the polygon.
	* @param sides - The number of sides of the polygon. Must be 3 or more.
	* @param corner - The radius of the rounding of the corners.
	* @param rotation - The rotation angle of the polygon, in radians. Zero by default.
	* @returns The instance of the current object for chaining.
	*/
	roundPoly(x, y, radius, sides, corner, rotation) {
		this._tick++;
		this._activePath.roundPoly(x, y, radius, sides, corner, rotation);
		return this;
	}
	/**
	* Draws a shape with rounded corners. This function supports custom radius for each corner of the shape.
	* Optionally, corners can be rounded using a quadratic curve instead of an arc, providing a different aesthetic.
	* @param points - An array of `RoundedPoint` representing the corners of the shape to draw.
	* A minimum of 3 points is required.
	* @param radius - The default radius for the corners.
	* This radius is applied to all corners unless overridden in `points`.
	* @param useQuadratic - If set to true, rounded corners are drawn using a quadraticCurve
	*  method instead of an arc method. Defaults to false.
	* @param smoothness - Specifies the smoothness of the curve when `useQuadratic` is true.
	* Higher values make the curve smoother.
	* @returns The instance of the current object for chaining.
	*/
	roundShape(points, radius, useQuadratic, smoothness) {
		this._tick++;
		this._activePath.roundShape(points, radius, useQuadratic, smoothness);
		return this;
	}
	/**
	* Draw Rectangle with fillet corners. This is much like rounded rectangle
	* however it support negative numbers as well for the corner radius.
	* @param x - Upper left corner of rect
	* @param y - Upper right corner of rect
	* @param width - Width of rect
	* @param height - Height of rect
	* @param fillet - accept negative or positive values
	*/
	filletRect(x, y, width, height, fillet) {
		this._tick++;
		this._activePath.filletRect(x, y, width, height, fillet);
		return this;
	}
	/**
	* Draw Rectangle with chamfer corners. These are angled corners.
	* @param x - Upper left corner of rect
	* @param y - Upper right corner of rect
	* @param width - Width of rect
	* @param height - Height of rect
	* @param chamfer - non-zero real number, size of corner cutout
	* @param transform
	*/
	chamferRect(x, y, width, height, chamfer, transform) {
		this._tick++;
		this._activePath.chamferRect(x, y, width, height, chamfer, transform);
		return this;
	}
	/**
	* Draws a star shape centered at a specified location. This method allows for the creation
	*  of stars with a variable number of points, outer radius, optional inner radius, and rotation.
	* The star is drawn as a closed polygon with alternating outer and inner vertices to create the star's points.
	* An optional transformation can be applied to scale, rotate, or translate the star as needed.
	* @param x - The x-coordinate of the center of the star.
	* @param y - The y-coordinate of the center of the star.
	* @param points - The number of points of the star.
	* @param radius - The outer radius of the star (distance from the center to the outer points).
	* @param innerRadius - Optional. The inner radius of the star
	* (distance from the center to the inner points between the outer points).
	* If not provided, defaults to half of the `radius`.
	* @param rotation - Optional. The rotation of the star in radians, where 0 is aligned with the y-axis.
	* Defaults to 0, meaning one point is directly upward.
	* @returns The instance of the current object for chaining further drawing commands.
	*/
	star(x, y, points, radius, innerRadius = 0, rotation = 0) {
		this._tick++;
		this._activePath.star(x, y, points, radius, innerRadius, rotation, this._transform.clone());
		return this;
	}
	/**
	* Parses and renders an SVG string into the graphics context. This allows for complex shapes and paths
	* defined in SVG format to be drawn within the graphics context.
	* @param svg - The SVG string to be parsed and rendered.
	*/
	svg(svg) {
		this._tick++;
		SVGParser(svg, this);
		return this;
	}
	/**
	* Restores the most recently saved graphics state by popping the top of the graphics state stack.
	* This includes transformations, fill styles, and stroke styles.
	*/
	restore() {
		const state = this._stateStack.pop();
		if (state) {
			this._transform = state.transform;
			this._fillStyle = state.fillStyle;
			this._strokeStyle = state.strokeStyle;
		}
		return this;
	}
	/** Saves the current graphics state, including transformations, fill styles, and stroke styles, onto a stack. */
	save() {
		this._stateStack.push({
			transform: this._transform.clone(),
			fillStyle: { ...this._fillStyle },
			strokeStyle: { ...this._strokeStyle }
		});
		return this;
	}
	/**
	* Returns the current transformation matrix of the graphics context.
	* @returns The current transformation matrix.
	*/
	getTransform() {
		return this._transform;
	}
	/**
	* Resets the current transformation matrix to the identity matrix, effectively removing any transformations (rotation, scaling, translation) previously applied.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	resetTransform() {
		this._transform.identity();
		return this;
	}
	/**
	* Applies a rotation transformation to the graphics context around the current origin.
	* @param angle - The angle of rotation in radians.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	rotate(angle) {
		this._transform.rotate(angle);
		return this;
	}
	/**
	* Applies a scaling transformation to the graphics context, scaling drawings by x horizontally and by y vertically.
	* @param x - The scale factor in the horizontal direction.
	* @param y - (Optional) The scale factor in the vertical direction. If not specified, the x value is used for both directions.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	scale(x, y = x) {
		this._transform.scale(x, y);
		return this;
	}
	setTransform(a, b, c, d, dx, dy) {
		if (a instanceof Matrix) {
			this._transform.set(a.a, a.b, a.c, a.d, a.tx, a.ty);
			return this;
		}
		this._transform.set(a, b, c, d, dx, dy);
		return this;
	}
	transform(a, b, c, d, dx, dy) {
		if (a instanceof Matrix) {
			this._transform.append(a);
			return this;
		}
		tempMatrix$2.set(a, b, c, d, dx, dy);
		this._transform.append(tempMatrix$2);
		return this;
	}
	/**
	* Applies a translation transformation to the graphics context, moving the origin by the specified amounts.
	* @param x - The amount to translate in the horizontal direction.
	* @param y - (Optional) The amount to translate in the vertical direction. If not specified, the x value is used for both directions.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	translate(x, y = x) {
		this._transform.translate(x, y);
		return this;
	}
	/**
	* Clears all drawing commands from the graphics context, effectively resetting it. This includes clearing the path,
	* and optionally resetting transformations to the identity matrix.
	* @returns The instance of the current GraphicsContext for method chaining.
	*/
	clear() {
		this._activePath.clear();
		this.instructions.length = 0;
		this.resetTransform();
		this.onUpdate();
		return this;
	}
	onUpdate() {
		this._boundsDirty = true;
		this.dirty = true;
		this.emit("update", this, 16);
	}
	/** The bounds of the graphic shape. */
	get bounds() {
		if (!this._boundsDirty) return this._bounds;
		this._boundsDirty = false;
		const bounds = this._bounds;
		bounds.clear();
		for (let i = 0; i < this.instructions.length; i++) {
			const instruction = this.instructions[i];
			const action = instruction.action;
			if (action === "fill") {
				const data = instruction.data;
				bounds.addBounds(data.path.bounds);
			} else if (action === "texture") {
				const data = instruction.data;
				bounds.addFrame(data.dx, data.dy, data.dx + data.dw, data.dy + data.dh, data.transform);
			}
			if (action === "stroke") {
				const data = instruction.data;
				const alignment = data.style.alignment;
				let outerPadding = data.style.width * (1 - alignment);
				if (data.style.join === "miter") outerPadding *= getMaxMiterRatio(data.path, data.style.miterLimit);
				const _bounds = data.path.bounds;
				bounds.addFrame(_bounds.minX - outerPadding, _bounds.minY - outerPadding, _bounds.maxX + outerPadding, _bounds.maxY + outerPadding);
			}
		}
		if (!bounds.isValid) bounds.set(0, 0, 0, 0);
		return bounds;
	}
	/**
	* Check to see if a point is contained within this geometry.
	* @param point - Point to check if it's contained.
	* @returns {boolean} `true` if the point is contained within geometry.
	*/
	containsPoint(point) {
		if (!this.bounds.containsPoint(point.x, point.y)) return false;
		const instructions = this.instructions;
		let hasHit = false;
		for (let k = 0; k < instructions.length; k++) {
			const instruction = instructions[k];
			const data = instruction.data;
			const path = data.path;
			if (!instruction.action || !path) continue;
			const style = data.style;
			const shapes = path.shapePath.shapePrimitives;
			for (let i = 0; i < shapes.length; i++) {
				const shape = shapes[i].shape;
				if (!style || !shape) continue;
				const transform = shapes[i].transform;
				const transformedPoint = transform ? transform.applyInverse(point, tmpPoint) : point;
				if (instruction.action === "fill") hasHit = shape.contains(transformedPoint.x, transformedPoint.y);
				else {
					const strokeStyle = style;
					hasHit = shape.strokeContains(transformedPoint.x, transformedPoint.y, strokeStyle.width, strokeStyle.alignment);
				}
				const holes = data.hole;
				if (holes) {
					const holeShapes = holes.shapePath?.shapePrimitives;
					if (holeShapes) {
						for (let j = 0; j < holeShapes.length; j++) if (holeShapes[j].shape.contains(transformedPoint.x, transformedPoint.y)) hasHit = false;
					}
				}
				if (hasHit) return true;
			}
		}
		return hasHit;
	}
	/** Unloads the GPU data from the graphics context. */
	unload() {
		this.emit("unload", this);
		for (const key in this._gpuData) this._gpuData[key]?.destroy();
		this._gpuData = /* @__PURE__ */ Object.create(null);
	}
	/**
	* Destroys the GraphicsData object.
	* @param options - Options parameter. A boolean will act as if all options
	*  have been set to that value
	* @example
	* context.destroy();
	* context.destroy(true);
	* context.destroy({ texture: true, textureSource: true });
	*/
	destroy(options = false) {
		if (this.destroyed) return;
		this.destroyed = true;
		this._stateStack.length = 0;
		this._transform = null;
		this.unload();
		this.emit("destroy", this);
		this.removeAllListeners();
		if (typeof options === "boolean" ? options : options?.texture) {
			const destroyTextureSource = typeof options === "boolean" ? options : options?.textureSource;
			if (this._fillStyle.texture) this._fillStyle.fill && "uid" in this._fillStyle.fill ? this._fillStyle.fill.destroy() : this._fillStyle.texture.destroy(destroyTextureSource);
			if (this._strokeStyle.texture) this._strokeStyle.fill && "uid" in this._strokeStyle.fill ? this._strokeStyle.fill.destroy() : this._strokeStyle.texture.destroy(destroyTextureSource);
		}
		this._fillStyle = null;
		this._strokeStyle = null;
		this.instructions = null;
		this._activePath = null;
		this._bounds = null;
		this._stateStack = null;
		this.customShader = null;
		this._transform = null;
	}
};
/** The default fill style to use when none is provided. */
_GraphicsContext.defaultFillStyle = {
	/** The color to use for the fill. */
	color: 16777215,
	/** The alpha value to use for the fill. */
	alpha: 1,
	/** The texture to use for the fill. */
	texture: Texture.WHITE,
	/** The matrix to apply. */
	matrix: null,
	/** The fill pattern to use. */
	fill: null,
	/** Whether coordinates are 'global' or 'local' */
	textureSpace: "local"
};
/** The default stroke style to use when none is provided. */
_GraphicsContext.defaultStrokeStyle = {
	/** The width of the stroke. */
	width: 1,
	/** The color to use for the stroke. */
	color: 16777215,
	/** The alpha value to use for the stroke. */
	alpha: 1,
	/** The alignment of the stroke. */
	alignment: .5,
	/** The miter limit to use. */
	miterLimit: 10,
	/** The line cap style to use. */
	cap: "butt",
	/** The line join style to use. */
	join: "miter",
	/** The texture to use for the fill. */
	texture: Texture.WHITE,
	/** The matrix to apply. */
	matrix: null,
	/** The fill pattern to use. */
	fill: null,
	/** Whether coordinates are 'global' or 'local' */
	textureSpace: "local",
	/** If the stroke is a pixel line. */
	pixelLine: false
};
var GraphicsContext = _GraphicsContext;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/canvas/CanvasGraphicsContextSystem.mjs
var CanvasGraphicsContext = class {
	constructor() {
		/**
		* Whether this context can be batched.
		* @advanced
		*/
		this.isBatchable = false;
	}
	/**
	* Reset cached canvas data.
	* @advanced
	*/
	reset() {
		this.isBatchable = false;
		this.context = null;
		if (this.graphicsData) {
			this.graphicsData.destroy();
			this.graphicsData = null;
		}
	}
	/**
	* Destroy the cached data.
	* @advanced
	*/
	destroy() {
		this.reset();
	}
};
var CanvasGraphicsContextRenderData = class {
	constructor() {
		/**
		* Instructions for canvas rendering.
		* @advanced
		*/
		this.instructions = new InstructionSet();
	}
	/**
	* Initialize render data.
	* @advanced
	*/
	init() {
		this.instructions.reset();
	}
	/**
	* Destroy render data.
	* @advanced
	*/
	destroy() {
		this.instructions.destroy();
		this.instructions = null;
	}
};
var _CanvasGraphicsContextSystem = class _CanvasGraphicsContextSystem {
	constructor(renderer) {
		this._renderer = renderer;
		this._managedContexts = new GCManagedHash({
			renderer,
			type: "resource",
			name: "graphicsContext"
		});
	}
	/**
	* Runner init called, update the default options
	* @ignore
	*/
	init(options) {
		_CanvasGraphicsContextSystem.defaultOptions.bezierSmoothness = options?.bezierSmoothness ?? _CanvasGraphicsContextSystem.defaultOptions.bezierSmoothness;
	}
	/**
	* Returns the render data for a given GraphicsContext.
	* @param context - The GraphicsContext to get the render data for.
	* @internal
	*/
	getContextRenderData(context) {
		return this.getGpuContext(context).graphicsData || this._initContextRenderData(context);
	}
	/**
	* Updates the GPU context for a given GraphicsContext.
	* @param context - The GraphicsContext to update.
	* @returns The updated CanvasGraphicsContext.
	* @internal
	*/
	updateGpuContext(context) {
		const gpuData = context._gpuData;
		const hasContext = !!gpuData[this._renderer.uid];
		const gpuContext = gpuData[this._renderer.uid] || this._initContext(context);
		if (context.dirty || !hasContext) {
			if (hasContext) gpuContext.reset();
			gpuContext.isBatchable = false;
			context.dirty = false;
		}
		return gpuContext;
	}
	/**
	* Returns the CanvasGraphicsContext for a given GraphicsContext.
	* If it does not exist, it will initialize a new one.
	* @param context - The GraphicsContext to get the CanvasGraphicsContext for.
	* @returns The CanvasGraphicsContext for the given GraphicsContext.
	* @internal
	*/
	getGpuContext(context) {
		return context._gpuData[this._renderer.uid] || this._initContext(context);
	}
	_initContextRenderData(context) {
		const renderData = new CanvasGraphicsContextRenderData();
		const gpuContext = this.getGpuContext(context);
		gpuContext.graphicsData = renderData;
		renderData.init();
		return renderData;
	}
	_initContext(context) {
		const gpuContext = new CanvasGraphicsContext();
		gpuContext.context = context;
		context._gpuData[this._renderer.uid] = gpuContext;
		this._managedContexts.add(context);
		return gpuContext;
	}
	destroy() {
		this._managedContexts.destroy();
		this._renderer = null;
	}
};
/** @ignore */
_CanvasGraphicsContextSystem.extension = {
	type: [ExtensionType.CanvasSystem],
	name: "graphicsContext"
};
/** The default options for the GraphicsContextSystem. */
_CanvasGraphicsContextSystem.defaultOptions = { 
/**
* A value from 0 to 1 that controls the smoothness of bezier curves (the higher the smoother)
* @default 0.5
*/
bezierSmoothness: .5 };
var CanvasGraphicsContextSystem = _CanvasGraphicsContextSystem;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/canvas/CanvasGraphicsPipe.mjs
var CanvasGraphicsPipe = class {
	constructor(renderer, adaptor) {
		this.state = State.for2d();
		this.renderer = renderer;
		this._adaptor = adaptor;
		this.renderer.runners.contextChange.add(this);
		this._managedGraphics = new GCManagedHash({
			renderer,
			type: "renderable",
			priority: -1,
			name: "graphics"
		});
	}
	contextChange() {
		this._adaptor.contextChange(this.renderer);
	}
	validateRenderable(_graphics) {
		return false;
	}
	addRenderable(graphics, instructionSet) {
		this._managedGraphics.add(graphics);
		this.renderer.renderPipes.batch.break(instructionSet);
		instructionSet.add(graphics);
	}
	updateRenderable(_graphics) {}
	execute(graphics) {
		if (!graphics.isRenderable) return;
		this._adaptor.execute(this, graphics);
	}
	destroy() {
		this._managedGraphics.destroy();
		this.renderer = null;
		this._adaptor.destroy();
		this._adaptor = null;
	}
};
/** @ignore */
CanvasGraphicsPipe.extension = {
	type: [ExtensionType.CanvasPipes],
	name: "graphics"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/AbstractGraphicsPipe.mjs
var GraphicsGpuData = class {
	constructor() {
		this.batches = [];
		this.batched = false;
	}
	destroy() {
		this.batches.forEach((batch) => {
			BigPool.return(batch);
		});
		this.batches.length = 0;
	}
};
var AbstractGraphicsPipe = class {
	constructor(renderer, adaptor, name) {
		this.state = State.for2d();
		this.renderer = renderer;
		this._adaptor = adaptor;
		this.renderer.runners.contextChange.add(this);
		this._managedGraphics = new GCManagedHash({
			renderer,
			type: "renderable",
			priority: -1,
			name
		});
	}
	contextChange() {
		this._adaptor.contextChange(this.renderer);
	}
	validateRenderable(graphics) {
		const context = graphics.context;
		const wasBatched = !!graphics._gpuData;
		const gpuContext = this._contextSystem.updateGpuContext(context);
		if (gpuContext.isBatchable || wasBatched !== gpuContext.isBatchable) return true;
		return false;
	}
	addRenderable(graphics, instructionSet) {
		const gpuContext = this._contextSystem.updateGpuContext(graphics.context);
		if (graphics.didViewUpdate || !graphics._gpuData[this.renderer.uid]) this._rebuild(graphics);
		if (gpuContext.isBatchable) this._addToBatcher(graphics, instructionSet);
		else {
			this.renderer.renderPipes.batch.break(instructionSet);
			instructionSet.add(graphics);
		}
	}
	updateRenderable(graphics) {
		const batches = this._getGpuDataForRenderable(graphics).batches;
		for (let i = 0; i < batches.length; i++) {
			const batch = batches[i];
			batch._batcher.updateElement(batch);
		}
	}
	execute(graphics) {
		if (!graphics.isRenderable) return;
		const renderer = this.renderer;
		const context = graphics.context;
		if (!this._contextSystem.getGpuContext(context).batches.length) return;
		const shader = context.customShader || this._adaptor.shader;
		this.state.blendMode = graphics.groupBlendMode;
		const localUniforms = shader.resources.localUniforms.uniforms;
		localUniforms.uTransformMatrix = graphics.groupTransform;
		localUniforms.uRound = renderer._roundPixels | graphics._roundPixels;
		color32BitToUniform(graphics.groupColorAlpha, localUniforms.uColor, 0);
		this._adaptor.execute(this, graphics);
	}
	_rebuild(graphics) {
		const gpuData = this._getGpuDataForRenderable(graphics);
		const gpuContext = this._contextSystem.updateGpuContext(graphics.context);
		gpuData.destroy();
		if (gpuContext.isBatchable) this._updateBatchesForRenderable(graphics, gpuData);
	}
	_addToBatcher(graphics, instructionSet) {
		const batchPipe = this.renderer.renderPipes.batch;
		const batches = this._getGpuDataForRenderable(graphics).batches;
		for (let i = 0; i < batches.length; i++) {
			const batch = batches[i];
			batchPipe.addToBatch(batch, instructionSet);
		}
	}
	_getGpuDataForRenderable(graphics) {
		return graphics._gpuData[this.renderer.uid] || this._initGpuDataForRenderable(graphics);
	}
	_initGpuDataForRenderable(graphics) {
		const gpuData = new GraphicsGpuData();
		graphics._gpuData[this.renderer.uid] = gpuData;
		this._managedGraphics.add(graphics);
		return gpuData;
	}
	_updateBatchesForRenderable(graphics, gpuData) {
		const gpuContext = this._contextSystem.getGpuContext(graphics.context);
		const roundPixels = this.renderer._roundPixels | graphics._roundPixels;
		gpuData.batches = gpuContext.batches.map((batch) => {
			const batchClone = BigPool.get(this._batchableClass);
			batch.copyTo(batchClone);
			batchClone.renderable = graphics;
			batchClone.roundPixels = roundPixels;
			return batchClone;
		});
	}
	destroy() {
		this._managedGraphics.destroy();
		this.renderer = null;
		this._adaptor.destroy();
		this._adaptor = null;
		this.state = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/GraphicsPipe.mjs
var GraphicsPipe = class extends AbstractGraphicsPipe {
	constructor(renderer, adaptor) {
		super(renderer, adaptor, "graphics");
		this._batchableClass = BatchableGraphics;
	}
	get _contextSystem() {
		return this.renderer.graphicsContext;
	}
};
/** @ignore */
GraphicsPipe.extension = {
	type: [ExtensionType.WebGLPipes, ExtensionType.WebGPUPipes],
	name: "graphics"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/init.mjs
extensions.add(CanvasGraphicsPipe);
extensions.add(GraphicsPipe);
extensions.add(CanvasGraphicsContextSystem);
extensions.add(GraphicsContextSystem);
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/shared/Graphics.mjs
var Graphics = class Graphics extends ViewContainer {
	/**
	* Creates a new Graphics object.
	* @param options - Options for the Graphics.
	*/
	constructor(options) {
		if (options instanceof GraphicsContext) options = { context: options };
		const { context, roundPixels, ...rest } = options || {};
		super({
			label: "Graphics",
			...rest
		});
		/** @internal */
		this.renderPipeId = "graphics";
		if (!context) {
			this.context = this._ownedContext = new GraphicsContext();
			this.context.autoGarbageCollect = this.autoGarbageCollect;
		} else this.context = context;
		this.didViewUpdate = true;
		this.allowChildren = false;
		this.roundPixels = roundPixels ?? false;
	}
	set context(context) {
		if (context === this._context) return;
		if (this._context) {
			this._context.off("update", this.onViewUpdate, this);
			this._context.off("unload", this.unload, this);
		}
		this._context = context;
		this._context.on("update", this.onViewUpdate, this);
		this._context.on("unload", this.unload, this);
		this.onViewUpdate();
	}
	/**
	* The underlying graphics context used for drawing operations.
	* Controls how shapes and paths are rendered.
	* @example
	* ```ts
	* // Create a shared context
	* const sharedContext = new GraphicsContext();
	*
	* // Create graphics objects sharing the same context
	* const graphics1 = new Graphics();
	* const graphics2 = new Graphics();
	*
	* // Assign shared context
	* graphics1.context = sharedContext;
	* graphics2.context = sharedContext;
	*
	* // Both graphics will show the same shapes
	* sharedContext
	*     .rect(0, 0, 100, 100)
	*     .fill({ color: 0xff0000 });
	* ```
	* @see {@link GraphicsContext} For drawing operations
	* @see {@link GraphicsOptions} For context configuration
	*/
	get context() {
		return this._context;
	}
	/**
	* The local bounds of the graphics object.
	* Returns the boundaries after all graphical operations but before any transforms.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Draw a shape
	* graphics
	*     .rect(0, 0, 100, 100)
	*     .fill({ color: 0xff0000 });
	*
	* // Get bounds information
	* const bounds = graphics.bounds;
	* console.log(bounds.width);  // 100
	* console.log(bounds.height); // 100
	* ```
	* @readonly
	* @see {@link Bounds} For bounds operations
	* @see {@link Container#getBounds} For transformed bounds
	*/
	get bounds() {
		return this._context.bounds;
	}
	/**
	* Graphics objects do not need to update their bounds as the context handles this.
	* @private
	*/
	updateBounds() {}
	/**
	* Checks if the object contains the given point.
	* Returns true if the point lies within the Graphics object's rendered area.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Draw a shape
	* graphics
	*     .rect(0, 0, 100, 100)
	*     .fill({ color: 0xff0000 });
	*
	* // Check point intersection
	* if (graphics.containsPoint({ x: 50, y: 50 })) {
	*     console.log('Point is inside rectangle!');
	* }
	* ```
	* @param point - The point to check in local coordinates
	* @returns True if the point is inside the Graphics object
	* @see {@link Graphics#bounds} For bounding box checks
	* @see {@link PointData} For point data structure
	*/
	containsPoint(point) {
		return this._context.containsPoint(point);
	}
	/**
	* Destroys this graphics renderable and optionally its context.
	* @param options - Options parameter. A boolean will act as if all options
	*
	* If the context was created by this graphics and `destroy(false)` or `destroy()` is called
	* then the context will still be destroyed.
	*
	* If you want to explicitly not destroy this context that this graphics created,
	* then you should pass destroy({ context: false })
	*
	* If the context was passed in as an argument to the constructor then it will not be destroyed
	* @example
	* ```ts
	* // Destroy the graphics and its context
	* graphics.destroy();
	* graphics.destroy(true);
	* graphics.destroy({ context: true, texture: true, textureSource: true });
	* ```
	*/
	destroy(options) {
		if (this._ownedContext && !options) this._ownedContext.destroy(options);
		else if (options === true || options?.context === true) this._context.destroy(options);
		this._context?.off("update", this.onViewUpdate, this);
		this._context?.off("unload", this.unload, this);
		this._ownedContext = null;
		this._context = null;
		super.destroy(options);
	}
	/**
	* @param now - The current time in milliseconds.
	* @internal
	*/
	_onTouch(now) {
		this._gcLastUsed = now;
		this._context._gcLastUsed = now;
	}
	_callContextMethod(method, args) {
		this.context[method](...args);
		return this;
	}
	/**
	* Sets the current fill style of the graphics context.
	* The fill style can be a color, gradient, pattern, or a complex style object.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Basic color fill
	* graphics
	*     .setFillStyle({ color: 0xff0000 }) // Red fill
	*     .rect(0, 0, 100, 100)
	*     .fill();
	*
	* // Gradient fill
	* const gradient = new FillGradient({
	*    end: { x: 1, y: 0 },
	*    colorStops: [
	*         { offset: 0, color: 0xff0000 }, // Red at start
	*         { offset: 0.5, color: 0x00ff00 }, // Green at middle
	*         { offset: 1, color: 0x0000ff }, // Blue at end
	*    ],
	* });
	*
	* graphics
	*     .setFillStyle(gradient)
	*     .circle(100, 100, 50)
	*     .fill();
	*
	* // Pattern fill
	* const pattern = new FillPattern(texture);
	* graphics
	*     .setFillStyle({
	*         fill: pattern,
	*         alpha: 0.5
	*     })
	*     .rect(0, 0, 200, 200)
	*     .fill();
	* ```
	* @param {FillInput} args - The fill style to apply
	* @returns The Graphics instance for chaining
	* @see {@link FillStyle} For fill style options
	* @see {@link FillGradient} For gradient fills
	* @see {@link FillPattern} For pattern fills
	*/
	setFillStyle(...args) {
		return this._callContextMethod("setFillStyle", args);
	}
	/**
	* Sets the current stroke style of the graphics context.
	* Similar to fill styles, stroke styles can encompass colors, gradients, patterns, or more detailed configurations.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Basic color stroke
	* graphics
	*     .setStrokeStyle({
	*         width: 2,
	*         color: 0x000000
	*     })
	*     .rect(0, 0, 100, 100)
	*     .stroke();
	*
	* // Complex stroke style
	* graphics
	*     .setStrokeStyle({
	*         width: 4,
	*         color: 0xff0000,
	*         alpha: 0.5,
	*         join: 'round',
	*         cap: 'round',
	*         alignment: 0.5
	*     })
	*     .circle(100, 100, 50)
	*     .stroke();
	*
	* // Gradient stroke
	* const gradient = new FillGradient({
	*    end: { x: 1, y: 0 },
	*    colorStops: [
	*         { offset: 0, color: 0xff0000 }, // Red at start
	*         { offset: 0.5, color: 0x00ff00 }, // Green at middle
	*         { offset: 1, color: 0x0000ff }, // Blue at end
	*    ],
	* });
	*
	* graphics
	*     .setStrokeStyle({
	*         width: 10,
	*         fill: gradient
	*     })
	*     .poly([0,0, 100,50, 0,100])
	*     .stroke();
	* ```
	* @param {StrokeInput} args - The stroke style to apply
	* @returns The Graphics instance for chaining
	* @see {@link StrokeStyle} For stroke style options
	* @see {@link FillGradient} For gradient strokes
	* @see {@link FillPattern} For pattern strokes
	*/
	setStrokeStyle(...args) {
		return this._callContextMethod("setStrokeStyle", args);
	}
	fill(...args) {
		return this._callContextMethod("fill", args);
	}
	/**
	* Strokes the current path with the current stroke style or specified style.
	* Outlines the shape using the stroke settings.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Stroke with direct color
	* graphics
	*     .circle(50, 50, 25)
	*     .stroke({
	*         width: 2,
	*         color: 0xff0000
	*     }); // 2px red stroke
	*
	* // Fill with texture
	* graphics
	*    .rect(0, 0, 100, 100)
	*    .stroke(myTexture); // Fill with texture
	*
	* // Stroke with gradient
	* const gradient = new FillGradient({
	*     end: { x: 1, y: 0 },
	*     colorStops: [
	*         { offset: 0, color: 0xff0000 },
	*         { offset: 0.5, color: 0x00ff00 },
	*         { offset: 1, color: 0x0000ff },
	*     ],
	* });
	*
	* graphics
	*     .rect(0, 0, 100, 100)
	*     .stroke({
	*         width: 4,
	*         fill: gradient,
	*         alignment: 0.5,
	*         join: 'round'
	*     });
	* ```
	* @param {StrokeStyle} args - Optional stroke style to apply. Can be:
	* - A stroke style object with width, color, etc.
	* - A gradient
	* - A pattern
	* If omitted, uses current stroke style.
	* @returns The Graphics instance for chaining
	* @see {@link StrokeStyle} For stroke style options
	* @see {@link FillGradient} For gradient strokes
	* @see {@link setStrokeStyle} For setting default stroke style
	*/
	stroke(...args) {
		return this._callContextMethod("stroke", args);
	}
	texture(...args) {
		return this._callContextMethod("texture", args);
	}
	/**
	* Resets the current path. Any previous path and its commands are discarded and a new path is
	* started. This is typically called before beginning a new shape or series of drawing commands.
	* @example
	* ```ts
	* const graphics = new Graphics();
	* graphics
	*     .circle(150, 150, 50)
	*     .fill({ color: 0x00ff00 })
	*     .beginPath() // Starts a new path
	*     .circle(250, 150, 50)
	*     .fill({ color: 0x0000ff });
	* ```
	* @returns The Graphics instance for chaining
	* @see {@link Graphics#moveTo} For starting a new subpath
	* @see {@link Graphics#closePath} For closing the current path
	*/
	beginPath() {
		return this._callContextMethod("beginPath", []);
	}
	/**
	* Applies a cutout to the last drawn shape. This is used to create holes or complex shapes by
	* subtracting a path from the previously drawn path.
	*
	* If a hole is not completely in a shape, it will fail to cut correctly.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Draw outer circle
	* graphics
	*     .circle(100, 100, 50)
	*     .fill({ color: 0xff0000 });
	*     .circle(100, 100, 25) // Inner circle
	*     .cut() // Cuts out the inner circle from the outer circle
	* ```
	*/
	cut() {
		return this._callContextMethod("cut", []);
	}
	arc(...args) {
		return this._callContextMethod("arc", args);
	}
	arcTo(...args) {
		return this._callContextMethod("arcTo", args);
	}
	arcToSvg(...args) {
		return this._callContextMethod("arcToSvg", args);
	}
	bezierCurveTo(...args) {
		return this._callContextMethod("bezierCurveTo", args);
	}
	/**
	* Closes the current path by drawing a straight line back to the start point.
	*
	* This is useful for completing shapes and ensuring they are properly closed for fills.
	* @example
	* ```ts
	* // Create a triangle with closed path
	* const graphics = new Graphics();
	* graphics
	*     .moveTo(50, 50)
	*     .lineTo(100, 100)
	*     .lineTo(0, 100)
	*     .closePath()
	* ```
	* @returns The Graphics instance for method chaining
	* @see {@link Graphics#beginPath} For starting a new path
	* @see {@link Graphics#fill} For filling closed paths
	* @see {@link Graphics#stroke} For stroking paths
	*/
	closePath() {
		return this._callContextMethod("closePath", []);
	}
	ellipse(...args) {
		return this._callContextMethod("ellipse", args);
	}
	circle(...args) {
		return this._callContextMethod("circle", args);
	}
	path(...args) {
		return this._callContextMethod("path", args);
	}
	lineTo(...args) {
		return this._callContextMethod("lineTo", args);
	}
	moveTo(...args) {
		return this._callContextMethod("moveTo", args);
	}
	quadraticCurveTo(...args) {
		return this._callContextMethod("quadraticCurveTo", args);
	}
	rect(...args) {
		return this._callContextMethod("rect", args);
	}
	roundRect(...args) {
		return this._callContextMethod("roundRect", args);
	}
	poly(...args) {
		return this._callContextMethod("poly", args);
	}
	regularPoly(...args) {
		return this._callContextMethod("regularPoly", args);
	}
	roundPoly(...args) {
		return this._callContextMethod("roundPoly", args);
	}
	roundShape(...args) {
		return this._callContextMethod("roundShape", args);
	}
	filletRect(...args) {
		return this._callContextMethod("filletRect", args);
	}
	chamferRect(...args) {
		return this._callContextMethod("chamferRect", args);
	}
	star(...args) {
		return this._callContextMethod("star", args);
	}
	svg(...args) {
		return this._callContextMethod("svg", args);
	}
	restore(...args) {
		return this._callContextMethod("restore", args);
	}
	/**
	* Saves the current graphics state onto a stack. The state includes:
	* - Current transformation matrix
	* - Current fill style
	* - Current stroke style
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Save state before complex operations
	* graphics.save();
	*
	* // Create transformed and styled shape
	* graphics
	*     .translateTransform(100, 100)
	*     .rotateTransform(Math.PI / 4)
	*     .setFillStyle({
	*         color: 0xff0000,
	*         alpha: 0.5
	*     })
	*     .rect(-25, -25, 50, 50)
	*     .fill();
	*
	* // Restore to original state
	* graphics.restore();
	*
	* // Continue drawing with previous state
	* graphics
	*     .circle(50, 50, 25)
	*     .fill();
	* ```
	* @returns The Graphics instance for method chaining
	* @see {@link Graphics#restore} For restoring the saved state
	* @see {@link Graphics#setTransform} For setting transformations
	*/
	save() {
		return this._callContextMethod("save", []);
	}
	/**
	* Returns the current transformation matrix of the graphics context.
	* This matrix represents all accumulated transformations including translate, scale, and rotate.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Apply some transformations
	* graphics
	*     .translateTransform(100, 100)
	*     .rotateTransform(Math.PI / 4);
	*
	* // Get the current transform matrix
	* const matrix = graphics.getTransform();
	* console.log(matrix.tx, matrix.ty); // 100, 100
	*
	* // Use the matrix for other operations
	* graphics
	*     .setTransform(matrix)
	*     .circle(0, 0, 50)
	*     .fill({ color: 0xff0000 });
	* ```
	* @returns The current transformation matrix.
	* @see {@link Graphics#setTransform} For setting the transform matrix
	* @see {@link Matrix} For matrix operations
	*/
	getTransform() {
		return this.context.getTransform();
	}
	/**
	* Resets the current transformation matrix to the identity matrix, effectively removing
	* any transformations (rotation, scaling, translation) previously applied.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Apply transformations
	* graphics
	*     .translateTransform(100, 100)
	*     .scaleTransform(2, 2)
	*     .circle(0, 0, 25)
	*     .fill({ color: 0xff0000 });
	* // Reset transform to default state
	* graphics
	*     .resetTransform()
	*     .circle(50, 50, 25) // Will draw at actual coordinates
	*     .fill({ color: 0x00ff00 });
	* ```
	* @returns The Graphics instance for method chaining
	* @see {@link Graphics#getTransform} For getting the current transform
	* @see {@link Graphics#setTransform} For setting a specific transform
	* @see {@link Graphics#save} For saving the current transform state
	* @see {@link Graphics#restore} For restoring a previous transform state
	*/
	resetTransform() {
		return this._callContextMethod("resetTransform", []);
	}
	rotateTransform(...args) {
		return this._callContextMethod("rotate", args);
	}
	scaleTransform(...args) {
		return this._callContextMethod("scale", args);
	}
	setTransform(...args) {
		return this._callContextMethod("setTransform", args);
	}
	transform(...args) {
		return this._callContextMethod("transform", args);
	}
	translateTransform(...args) {
		return this._callContextMethod("translate", args);
	}
	/**
	* Clears all drawing commands from the graphics context, effectively resetting it.
	* This includes clearing the current path, fill style, stroke style, and transformations.
	*
	* > [!NOTE] Graphics objects are not designed to be continuously cleared and redrawn.
	* > Instead, they are intended to be used for static or semi-static graphics that
	* > can be redrawn as needed. Frequent clearing and redrawing may lead to performance issues.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Draw some shapes
	* graphics
	*     .circle(100, 100, 50)
	*     .fill({ color: 0xff0000 })
	*     .rect(200, 100, 100, 50)
	*     .fill({ color: 0x00ff00 });
	*
	* // Clear all graphics
	* graphics.clear();
	*
	* // Start fresh with new shapes
	* graphics
	*     .circle(150, 150, 30)
	*     .fill({ color: 0x0000ff });
	* ```
	* @returns The Graphics instance for method chaining
	* @see {@link Graphics#beginPath} For starting a new path without clearing styles
	* @see {@link Graphics#save} For saving the current state
	* @see {@link Graphics#restore} For restoring a previous state
	*/
	clear() {
		return this._callContextMethod("clear", []);
	}
	/**
	* Gets or sets the current fill style for the graphics context. The fill style determines
	* how shapes are filled when using the fill() method.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Basic color fill
	* graphics.fillStyle = {
	*     color: 0xff0000,  // Red
	*     alpha: 1
	* };
	*
	* // Using gradients
	* const gradient = new FillGradient({
	*     end: { x: 0, y: 1 }, // Vertical gradient
	*     stops: [
	*         { offset: 0, color: 0xff0000, alpha: 1 }, // Start color
	*         { offset: 1, color: 0x0000ff, alpha: 1 }  // End color
	*     ]
	* });
	*
	* graphics.fillStyle = {
	*     fill: gradient,
	*     alpha: 0.8
	* };
	*
	* // Using patterns
	* graphics.fillStyle = {
	*     texture: myTexture,
	*     alpha: 1,
	*     matrix: new Matrix()
	*         .scale(0.5, 0.5)
	*         .rotate(Math.PI / 4)
	* };
	* ```
	* @type {ConvertedFillStyle}
	* @see {@link FillStyle} For all available fill style options
	* @see {@link FillGradient} For creating gradient fills
	* @see {@link Graphics#fill} For applying the fill to paths
	*/
	get fillStyle() {
		return this._context.fillStyle;
	}
	set fillStyle(value) {
		this._context.fillStyle = value;
	}
	/**
	* Gets or sets the current stroke style for the graphics context. The stroke style determines
	* how paths are outlined when using the stroke() method.
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Basic stroke style
	* graphics.strokeStyle = {
	*     width: 2,
	*     color: 0xff0000,
	*     alpha: 1
	* };
	*
	* // Using with gradients
	* const gradient = new FillGradient({
	*   end: { x: 0, y: 1 },
	*   stops: [
	*       { offset: 0, color: 0xff0000, alpha: 1 },
	*       { offset: 1, color: 0x0000ff, alpha: 1 }
	*   ]
	* });
	*
	* graphics.strokeStyle = {
	*     width: 4,
	*     fill: gradient,
	*     alignment: 0.5,
	*     join: 'round',
	*     cap: 'round'
	* };
	*
	* // Complex stroke settings
	* graphics.strokeStyle = {
	*     width: 6,
	*     color: 0x00ff00,
	*     alpha: 0.5,
	*     join: 'miter',
	*     miterLimit: 10,
	* };
	* ```
	* @see {@link StrokeStyle} For all available stroke style options
	* @see {@link Graphics#stroke} For applying the stroke to paths
	*/
	get strokeStyle() {
		return this._context.strokeStyle;
	}
	set strokeStyle(value) {
		this._context.strokeStyle = value;
	}
	/**
	* Creates a new Graphics object that copies the current graphics content.
	* The clone can either share the same context (shallow clone) or have its own independent
	* context (deep clone).
	* @example
	* ```ts
	* const graphics = new Graphics();
	*
	* // Create original graphics content
	* graphics
	*     .circle(100, 100, 50)
	*     .fill({ color: 0xff0000 });
	*
	* // Create a shallow clone (shared context)
	* const shallowClone = graphics.clone();
	*
	* // Changes to original affect the clone
	* graphics
	*     .circle(200, 100, 30)
	*     .fill({ color: 0x00ff00 });
	*
	* // Create a deep clone (independent context)
	* const deepClone = graphics.clone(true);
	*
	* // Modify deep clone independently
	* deepClone
	*     .translateTransform(100, 100)
	*     .circle(0, 0, 40)
	*     .fill({ color: 0x0000ff });
	* ```
	* @param deep - Whether to create a deep clone of the graphics object.
	*              If false (default), the context will be shared between objects.
	*              If true, creates an independent copy of the context.
	* @returns A new Graphics instance with either shared or copied context
	* @see {@link Graphics#context} For accessing the underlying graphics context
	* @see {@link GraphicsContext} For understanding the shared context behavior
	*/
	clone(deep = false) {
		if (deep) return new Graphics(this._context.clone());
		this._ownedContext = null;
		return new Graphics(this._context);
	}
	/**
	* @param width
	* @param color
	* @param alpha
	* @deprecated since 8.0.0 Use {@link Graphics#setStrokeStyle} instead
	*/
	lineStyle(width, color, alpha) {
		deprecation(v8_0_0, "Graphics#lineStyle is no longer needed. Use Graphics#setStrokeStyle to set the stroke style.");
		const strokeStyle = {};
		width && (strokeStyle.width = width);
		color && (strokeStyle.color = color);
		alpha && (strokeStyle.alpha = alpha);
		this.context.strokeStyle = strokeStyle;
		return this;
	}
	/**
	* @param color
	* @param alpha
	* @deprecated since 8.0.0 Use {@link Graphics#fill} instead
	*/
	beginFill(color, alpha) {
		deprecation(v8_0_0, "Graphics#beginFill is no longer needed. Use Graphics#fill to fill the shape with the desired style.");
		const fillStyle = {};
		if (color !== void 0) fillStyle.color = color;
		if (alpha !== void 0) fillStyle.alpha = alpha;
		this.context.fillStyle = fillStyle;
		return this;
	}
	/**
	* @deprecated since 8.0.0 Use {@link Graphics#fill} instead
	*/
	endFill() {
		deprecation(v8_0_0, "Graphics#endFill is no longer needed. Use Graphics#fill to fill the shape with the desired style.");
		this.context.fill();
		const strokeStyle = this.context.strokeStyle;
		if (strokeStyle.width !== GraphicsContext.defaultStrokeStyle.width || strokeStyle.color !== GraphicsContext.defaultStrokeStyle.color || strokeStyle.alpha !== GraphicsContext.defaultStrokeStyle.alpha) this.context.stroke();
		return this;
	}
	/**
	* @param {...any} args
	* @deprecated since 8.0.0 Use {@link Graphics#circle} instead
	*/
	drawCircle(...args) {
		deprecation(v8_0_0, "Graphics#drawCircle has been renamed to Graphics#circle");
		return this._callContextMethod("circle", args);
	}
	/**
	* @param {...any} args
	* @deprecated since 8.0.0 Use {@link Graphics#ellipse} instead
	*/
	drawEllipse(...args) {
		deprecation(v8_0_0, "Graphics#drawEllipse has been renamed to Graphics#ellipse");
		return this._callContextMethod("ellipse", args);
	}
	/**
	* @param {...any} args
	* @deprecated since 8.0.0 Use {@link Graphics#poly} instead
	*/
	drawPolygon(...args) {
		deprecation(v8_0_0, "Graphics#drawPolygon has been renamed to Graphics#poly");
		return this._callContextMethod("poly", args);
	}
	/**
	* @param {...any} args
	* @deprecated since 8.0.0 Use {@link Graphics#rect} instead
	*/
	drawRect(...args) {
		deprecation(v8_0_0, "Graphics#drawRect has been renamed to Graphics#rect");
		return this._callContextMethod("rect", args);
	}
	/**
	* @param {...any} args
	* @deprecated since 8.0.0 Use {@link Graphics#roundRect} instead
	*/
	drawRoundedRect(...args) {
		deprecation(v8_0_0, "Graphics#drawRoundedRect has been renamed to Graphics#roundRect");
		return this._callContextMethod("roundRect", args);
	}
	/**
	* @param {...any} args
	* @deprecated since 8.0.0 Use {@link Graphics#star} instead
	*/
	drawStar(...args) {
		deprecation(v8_0_0, "Graphics#drawStar has been renamed to Graphics#star");
		return this._callContextMethod("star", args);
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/utils/browser/isSafari.mjs
function isSafari() {
	const { userAgent } = DOMAdapter.get().getNavigator();
	return /^((?!chrome|android).)*safari/i.test(userAgent);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/batcher/canvas/CanvasBatchAdaptor.mjs
var _CanvasBatchAdaptor = class _CanvasBatchAdaptor {
	static _getPatternRepeat(addressModeU, addressModeV) {
		const repeatU = addressModeU && addressModeU !== "clamp-to-edge";
		const repeatV = addressModeV && addressModeV !== "clamp-to-edge";
		if (repeatU && repeatV) return "repeat";
		if (repeatU) return "repeat-x";
		if (repeatV) return "repeat-y";
		return "no-repeat";
	}
	start(batchPipe, geometry, shader) {}
	execute(batchPipe, batch) {
		const elements = batch.elements;
		if (!elements || !elements.length) return;
		const renderer = batchPipe.renderer;
		const contextSystem = renderer.canvasContext;
		const context = contextSystem.activeContext;
		for (let i = 0; i < elements.length; i++) {
			const element = elements[i];
			if (!element.packAsQuad) continue;
			const quad = element;
			const texture = quad.texture;
			const source = texture ? canvasUtils.getCanvasSource(texture) : null;
			if (!source) continue;
			const textureStyle = texture.source.style;
			const smoothProperty = contextSystem.smoothProperty;
			const shouldSmooth = textureStyle.scaleMode !== "nearest";
			if (context[smoothProperty] !== shouldSmooth) context[smoothProperty] = shouldSmooth;
			contextSystem.setBlendMode(batch.blendMode);
			const globalColor = renderer.globalUniforms.globalUniformData?.worldColor ?? 4294967295;
			const argb = quad.color;
			const globalAlpha = (globalColor >>> 24 & 255) / 255;
			const quadAlpha = (argb >>> 24 & 255) / 255;
			const filterAlpha = renderer.filter?.alphaMultiplier ?? 1;
			const alpha = globalAlpha * quadAlpha * filterAlpha;
			if (alpha <= 0) continue;
			context.globalAlpha = alpha;
			const globalTint = globalColor & 16777215;
			const quadTint = argb & 16777215;
			const tint = bgr2rgb(multiplyHexColors(quadTint, globalTint));
			const frame = texture.frame;
			const repeatU = textureStyle.addressModeU ?? textureStyle.addressMode;
			const repeatV = textureStyle.addressModeV ?? textureStyle.addressMode;
			const repeat = _CanvasBatchAdaptor._getPatternRepeat(repeatU, repeatV);
			const resolution = texture.source._resolution ?? texture.source.resolution ?? 1;
			const isFromCachedRenderGroup = quad.renderable?.renderGroup?.isCachedAsTexture;
			const sx = frame.x * resolution;
			const sy = frame.y * resolution;
			const sw = frame.width * resolution;
			const sh = frame.height * resolution;
			const bounds = quad.bounds;
			const isRootTarget = renderer.renderTarget.renderTarget.isRoot;
			const dx = bounds.minX;
			const dy = bounds.minY;
			const dw = bounds.maxX - bounds.minX;
			const dh = bounds.maxY - bounds.minY;
			const rotate = texture.rotate;
			const uvs = texture.uvs;
			const uvMin = Math.min(uvs.x0, uvs.x1, uvs.x2, uvs.x3, uvs.y0, uvs.y1, uvs.y2, uvs.y3);
			const uvMax = Math.max(uvs.x0, uvs.x1, uvs.x2, uvs.x3, uvs.y0, uvs.y1, uvs.y2, uvs.y3);
			const needsRepeat = repeat !== "no-repeat" && (uvMin < 0 || uvMax > 1);
			const applyRotateTransform = rotate && !(!needsRepeat && (tint !== 16777215 || rotate));
			if (applyRotateTransform) {
				_CanvasBatchAdaptor._tempPatternMatrix.copyFrom(quad.transform);
				groupD8.matrixAppendRotationInv(_CanvasBatchAdaptor._tempPatternMatrix, rotate, dx, dy, dw, dh);
				contextSystem.setContextTransform(_CanvasBatchAdaptor._tempPatternMatrix, quad.roundPixels === 1, void 0, isFromCachedRenderGroup && isRootTarget);
			} else contextSystem.setContextTransform(quad.transform, quad.roundPixels === 1, void 0, isFromCachedRenderGroup && isRootTarget);
			const drawW = dw;
			const drawH = dh;
			let drawX = applyRotateTransform ? 0 : dx;
			let drawY = applyRotateTransform ? 0 : dy;
			if (!applyRotateTransform && quad.roundPixels === 1) {
				drawX |= 0;
				drawY |= 0;
			}
			if (needsRepeat) {
				let patternSource = source;
				const canTint = tint !== 16777215 && !rotate;
				const fitsFrame = frame.width <= texture.source.width && frame.height <= texture.source.height;
				if (canTint && fitsFrame) patternSource = canvasUtils.getTintedCanvas({ texture }, tint);
				const pattern = context.createPattern(patternSource, repeat);
				if (!pattern) continue;
				const denomX = drawW;
				const denomY = drawH;
				if (denomX === 0 || denomY === 0) continue;
				const invDx = 1 / denomX;
				const invDy = 1 / denomY;
				const a = (uvs.x1 - uvs.x0) * invDx;
				const b = (uvs.y1 - uvs.y0) * invDx;
				const c = (uvs.x3 - uvs.x0) * invDy;
				const d = (uvs.y3 - uvs.y0) * invDy;
				const tx = uvs.x0 - a * drawX - c * drawY;
				const ty = uvs.y0 - b * drawX - d * drawY;
				const pixelWidth = texture.source.pixelWidth;
				const pixelHeight = texture.source.pixelHeight;
				_CanvasBatchAdaptor._tempPatternMatrix.set(a * pixelWidth, b * pixelHeight, c * pixelWidth, d * pixelHeight, tx * pixelWidth, ty * pixelHeight);
				canvasUtils.applyPatternTransform(pattern, _CanvasBatchAdaptor._tempPatternMatrix);
				context.fillStyle = pattern;
				context.fillRect(drawX, drawY, drawW, drawH);
			} else {
				const processedSource = tint !== 16777215 || rotate ? canvasUtils.getTintedCanvas({ texture }, tint) : source;
				const isProcessed = processedSource !== source;
				context.drawImage(processedSource, isProcessed ? 0 : sx, isProcessed ? 0 : sy, isProcessed ? processedSource.width : sw, isProcessed ? processedSource.height : sh, drawX, drawY, drawW, drawH);
			}
		}
	}
};
_CanvasBatchAdaptor._tempPatternMatrix = new Matrix();
/** @ignore */
_CanvasBatchAdaptor.extension = {
	type: [ExtensionType.CanvasPipesAdaptor],
	name: "batch"
};
var CanvasBatchAdaptor = _CanvasBatchAdaptor;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/batcher/gl/GlBatchAdaptor.mjs
var GlBatchAdaptor = class {
	constructor() {
		this._tempState = State.for2d();
		/**
		* We only want to sync the a batched shaders uniforms once on first use
		* this is a hash of shader uids to a boolean value.  When the shader is first bound
		* we set the value to true.  When the shader is bound again we check the value and
		* if it is true we know that the uniforms have already been synced and we skip it.
		*/
		this._didUploadHash = {};
	}
	init(batcherPipe) {
		batcherPipe.renderer.runners.contextChange.add(this);
	}
	contextChange() {
		this._didUploadHash = {};
	}
	start(batchPipe, geometry, shader) {
		const renderer = batchPipe.renderer;
		const didUpload = this._didUploadHash[shader.uid];
		renderer.shader.bind(shader, didUpload);
		if (!didUpload) this._didUploadHash[shader.uid] = true;
		renderer.shader.updateUniformGroup(renderer.globalUniforms.uniformGroup);
		renderer.geometry.bind(geometry, shader.glProgram);
	}
	execute(batchPipe, batch) {
		const renderer = batchPipe.renderer;
		this._tempState.blendMode = batch.blendMode;
		renderer.state.set(this._tempState);
		const textures = batch.textures.textures;
		for (let i = 0; i < batch.textures.count; i++) renderer.texture.bind(textures[i], i);
		renderer.texture.unbindIntegerTextures(batch.textures.count);
		renderer.geometry.draw(batch.topology, batch.size, batch.start);
	}
};
/** @ignore */
GlBatchAdaptor.extension = {
	type: [ExtensionType.WebGLPipesAdaptor],
	name: "batch"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/batcher/gpu/GpuBatchAdaptor.mjs
var tempState = State.for2d();
var GpuBatchAdaptor = class {
	start(batchPipe, geometry, shader) {
		const renderer = batchPipe.renderer;
		const encoder = renderer.encoder;
		const program = shader.gpuProgram;
		this._shader = shader;
		this._geometry = geometry;
		encoder.setGeometry(geometry, program);
		tempState.blendMode = "normal";
		renderer.pipeline.getPipeline(geometry, program, tempState, void 0, shader._overrides);
		const globalUniformsBindGroup = renderer.globalUniforms.bindGroup;
		encoder.resetBindGroup(1);
		encoder.setBindGroup(0, globalUniformsBindGroup, program);
	}
	execute(batchPipe, batch) {
		const program = this._shader.gpuProgram;
		const renderer = batchPipe.renderer;
		const encoder = renderer.encoder;
		if (!batch.bindGroup) {
			const textureBatch = batch.textures;
			batch.bindGroup = getTextureBatchBindGroup(textureBatch.textures, textureBatch.count, renderer.limits.maxBatchableTextures);
		}
		tempState.blendMode = batch.blendMode;
		const gpuBindGroup = renderer.bindGroup.getBindGroup(batch.bindGroup, program, 1);
		const pipeline = renderer.pipeline.getPipeline(this._geometry, program, tempState, batch.topology, this._shader._overrides);
		batch.bindGroup._touch(renderer.gc.now);
		encoder.setPipeline(pipeline);
		encoder.renderPassEncoder.setBindGroup(1, gpuBindGroup);
		encoder.renderPassEncoder.drawIndexed(batch.size, 1, batch.start);
	}
};
/** @ignore */
GpuBatchAdaptor.extension = {
	type: [ExtensionType.WebGPUPipesAdaptor],
	name: "batch"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/mask/color/CanvasColorMaskPipe.mjs
var CanvasColorMaskPipe = class {
	constructor(renderer) {
		this._colorStack = [];
		this._colorStackIndex = 0;
		this._currentColor = 0;
		this._renderer = renderer;
	}
	buildStart() {
		this._colorStack[0] = 15;
		this._colorStackIndex = 1;
		this._currentColor = 15;
	}
	push(mask, _container, instructionSet) {
		this._renderer.renderPipes.batch.break(instructionSet);
		const colorStack = this._colorStack;
		colorStack[this._colorStackIndex] = colorStack[this._colorStackIndex - 1] & mask.mask;
		const currentColor = this._colorStack[this._colorStackIndex];
		if (currentColor !== this._currentColor) {
			this._currentColor = currentColor;
			instructionSet.add({
				renderPipeId: "colorMask",
				colorMask: currentColor,
				canBundle: false
			});
		}
		this._colorStackIndex++;
	}
	pop(_mask, _container, instructionSet) {
		this._renderer.renderPipes.batch.break(instructionSet);
		const colorStack = this._colorStack;
		this._colorStackIndex--;
		const currentColor = colorStack[this._colorStackIndex - 1];
		if (currentColor !== this._currentColor) {
			this._currentColor = currentColor;
			instructionSet.add({
				renderPipeId: "colorMask",
				colorMask: currentColor,
				canBundle: false
			});
		}
	}
	execute(_instruction) {}
	destroy() {
		this._renderer = null;
		this._colorStack = null;
	}
};
/** @ignore */
CanvasColorMaskPipe.extension = {
	type: [ExtensionType.CanvasPipes],
	name: "colorMask"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/mask/stencil/CanvasStencilMaskPipe.mjs
function buildRoundedRectPath$1(context, x, y, width, height, radius) {
	radius = Math.max(0, Math.min(radius, Math.min(width, height) / 2));
	context.moveTo(x + radius, y);
	context.lineTo(x + width - radius, y);
	context.quadraticCurveTo(x + width, y, x + width, y + radius);
	context.lineTo(x + width, y + height - radius);
	context.quadraticCurveTo(x + width, y + height, x + width - radius, y + height);
	context.lineTo(x + radius, y + height);
	context.quadraticCurveTo(x, y + height, x, y + height - radius);
	context.lineTo(x, y + radius);
	context.quadraticCurveTo(x, y, x + radius, y);
}
function buildShapePath$1(context, shape) {
	switch (shape.type) {
		case "rectangle": {
			const rect = shape;
			context.rect(rect.x, rect.y, rect.width, rect.height);
			break;
		}
		case "roundedRectangle": {
			const rect = shape;
			buildRoundedRectPath$1(context, rect.x, rect.y, rect.width, rect.height, rect.radius);
			break;
		}
		case "circle": {
			const circle = shape;
			context.moveTo(circle.x + circle.radius, circle.y);
			context.arc(circle.x, circle.y, circle.radius, 0, Math.PI * 2);
			break;
		}
		case "ellipse": {
			const ellipse = shape;
			if (context.ellipse) {
				context.moveTo(ellipse.x + ellipse.halfWidth, ellipse.y);
				context.ellipse(ellipse.x, ellipse.y, ellipse.halfWidth, ellipse.halfHeight, 0, 0, Math.PI * 2);
			} else {
				context.save();
				context.translate(ellipse.x, ellipse.y);
				context.scale(ellipse.halfWidth, ellipse.halfHeight);
				context.moveTo(1, 0);
				context.arc(0, 0, 1, 0, Math.PI * 2);
				context.restore();
			}
			break;
		}
		case "triangle": {
			const tri = shape;
			context.moveTo(tri.x, tri.y);
			context.lineTo(tri.x2, tri.y2);
			context.lineTo(tri.x3, tri.y3);
			context.closePath();
			break;
		}
		default: {
			const poly = shape;
			const points = poly.points;
			if (!points?.length) break;
			context.moveTo(points[0], points[1]);
			for (let i = 2; i < points.length; i += 2) context.lineTo(points[i], points[i + 1]);
			if (poly.closePath) context.closePath();
			break;
		}
	}
}
function buildStrokeMaskPath(context, shape, strokeStyle) {
	const points = [];
	const vertices = [];
	const indices = [];
	if (!shapeBuilders[shape.type]?.build(shape, points)) return false;
	buildLine(points, strokeStyle, false, shape.closePath ?? true, vertices, indices);
	for (let i = 0; i < indices.length; i += 3) {
		const i0 = indices[i] * 2;
		const i1 = indices[i + 1] * 2;
		const i2 = indices[i + 2] * 2;
		context.moveTo(vertices[i0], vertices[i0 + 1]);
		context.lineTo(vertices[i1], vertices[i1 + 1]);
		context.lineTo(vertices[i2], vertices[i2 + 1]);
		context.closePath();
	}
	return true;
}
function addHolePaths$1(context, holes) {
	if (!holes?.length) return false;
	for (let i = 0; i < holes.length; i++) {
		const hole = holes[i];
		if (!hole?.shape) continue;
		const transform = hole.transform;
		const hasTransform = transform && !transform.isIdentity();
		if (hasTransform) {
			context.save();
			context.transform(transform.a, transform.b, transform.c, transform.d, transform.tx, transform.ty);
		}
		buildShapePath$1(context, hole.shape);
		if (hasTransform) context.restore();
	}
	return true;
}
var CanvasStencilMaskPipe = class {
	constructor(renderer) {
		this._warnedMaskTypes = /* @__PURE__ */ new Set();
		this._canvasMaskStack = [];
		this._renderer = renderer;
	}
	push(mask, _container, instructionSet) {
		this._renderer.renderPipes.batch.break(instructionSet);
		instructionSet.add({
			renderPipeId: "stencilMask",
			action: "pushMaskBegin",
			mask,
			inverse: _container._maskOptions.inverse,
			canBundle: false
		});
	}
	pop(_mask, _container, instructionSet) {
		this._renderer.renderPipes.batch.break(instructionSet);
		instructionSet.add({
			renderPipeId: "stencilMask",
			action: "popMaskEnd",
			mask: _mask,
			inverse: _container._maskOptions.inverse,
			canBundle: false
		});
	}
	execute(instruction) {
		if (instruction.action !== "pushMaskBegin" && instruction.action !== "popMaskEnd") return;
		const canvasRenderer = this._renderer;
		const contextSystem = canvasRenderer.canvasContext;
		const context = contextSystem?.activeContext;
		if (!context) return;
		if (instruction.action === "popMaskEnd") {
			if (this._canvasMaskStack.pop()) context.restore();
			return;
		}
		if (instruction.inverse) this._warnOnce("inverse", "CanvasRenderer: inverse masks are not supported on Canvas2D; ignoring inverse flag.");
		const maskContainer = instruction.mask.mask;
		if (!(maskContainer instanceof Graphics)) {
			this._warnOnce("nonGraphics", "CanvasRenderer: only Graphics masks are supported in Canvas2D; skipping mask.");
			this._canvasMaskStack.push(false);
			return;
		}
		const graphics = maskContainer;
		const instructions = graphics.context?.instructions;
		if (!instructions?.length) {
			this._canvasMaskStack.push(false);
			return;
		}
		context.save();
		contextSystem.setContextTransform(graphics.groupTransform, (canvasRenderer._roundPixels | graphics._roundPixels) === 1);
		context.beginPath();
		let drewPath = false;
		let hasHoles = false;
		for (let i = 0; i < instructions.length; i++) {
			const instructionData = instructions[i];
			const action = instructionData.action;
			if (action !== "fill" && action !== "stroke") continue;
			const data = instructionData.data;
			const shapePath = data?.path?.shapePath;
			if (!shapePath?.shapePrimitives?.length) continue;
			const isStroke = action === "stroke";
			const shapePrimitives = shapePath.shapePrimitives;
			for (let j = 0; j < shapePrimitives.length; j++) {
				const primitive = shapePrimitives[j];
				if (!primitive?.shape) continue;
				const transform = primitive.transform;
				const hasTransform = transform && !transform.isIdentity();
				if (hasTransform) {
					context.save();
					context.transform(transform.a, transform.b, transform.c, transform.d, transform.tx, transform.ty);
				}
				if (isStroke && data.style) drewPath = buildStrokeMaskPath(context, primitive.shape, data.style) || drewPath;
				else {
					buildShapePath$1(context, primitive.shape);
					hasHoles = addHolePaths$1(context, primitive.holes) || hasHoles;
					drewPath = true;
				}
				if (hasTransform) context.restore();
			}
		}
		if (!drewPath) {
			context.restore();
			this._canvasMaskStack.push(false);
			return;
		}
		if (hasHoles) context.clip("evenodd");
		else context.clip();
		this._canvasMaskStack.push(true);
	}
	destroy() {
		this._renderer = null;
		this._warnedMaskTypes = null;
		this._canvasMaskStack = null;
	}
	_warnOnce(key, message) {
		if (this._warnedMaskTypes.has(key)) return;
		this._warnedMaskTypes.add(key);
		warn(message);
	}
};
CanvasStencilMaskPipe.extension = {
	type: [ExtensionType.CanvasPipes],
	name: "stencilMask"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/canvas/utils/mapCanvasBlendModesToPixi.mjs
var FALLBACK_BLEND = "source-over";
function mapCanvasBlendModesToPixi() {
	const supportsAdvanced = canUseNewCanvasBlendModes();
	const map = /* @__PURE__ */ Object.create(null);
	map.inherit = FALLBACK_BLEND;
	map.none = FALLBACK_BLEND;
	map.normal = "source-over";
	map.add = "lighter";
	map.multiply = supportsAdvanced ? "multiply" : FALLBACK_BLEND;
	map.screen = supportsAdvanced ? "screen" : FALLBACK_BLEND;
	map.overlay = supportsAdvanced ? "overlay" : FALLBACK_BLEND;
	map.darken = supportsAdvanced ? "darken" : FALLBACK_BLEND;
	map.lighten = supportsAdvanced ? "lighten" : FALLBACK_BLEND;
	map["color-dodge"] = supportsAdvanced ? "color-dodge" : FALLBACK_BLEND;
	map["color-burn"] = supportsAdvanced ? "color-burn" : FALLBACK_BLEND;
	map["hard-light"] = supportsAdvanced ? "hard-light" : FALLBACK_BLEND;
	map["soft-light"] = supportsAdvanced ? "soft-light" : FALLBACK_BLEND;
	map.difference = supportsAdvanced ? "difference" : FALLBACK_BLEND;
	map.exclusion = supportsAdvanced ? "exclusion" : FALLBACK_BLEND;
	map.saturation = supportsAdvanced ? "saturation" : FALLBACK_BLEND;
	map.color = supportsAdvanced ? "color" : FALLBACK_BLEND;
	map.luminosity = supportsAdvanced ? "luminosity" : FALLBACK_BLEND;
	map["linear-burn"] = supportsAdvanced ? "color-burn" : FALLBACK_BLEND;
	map["linear-dodge"] = supportsAdvanced ? "color-dodge" : FALLBACK_BLEND;
	map["linear-light"] = supportsAdvanced ? "hard-light" : FALLBACK_BLEND;
	map["pin-light"] = supportsAdvanced ? "hard-light" : FALLBACK_BLEND;
	map["vivid-light"] = supportsAdvanced ? "hard-light" : FALLBACK_BLEND;
	map["hard-mix"] = FALLBACK_BLEND;
	map.negation = supportsAdvanced ? "difference" : FALLBACK_BLEND;
	map["normal-npm"] = map.normal;
	map["add-npm"] = map.add;
	map["screen-npm"] = map.screen;
	map.erase = "destination-out";
	map.subtract = FALLBACK_BLEND;
	map.divide = FALLBACK_BLEND;
	map.min = FALLBACK_BLEND;
	map.max = FALLBACK_BLEND;
	return map;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/canvas/CanvasContextSystem.mjs
var tempMatrix$1 = new Matrix();
var CanvasContextSystem = class {
	/**
	* @param renderer - The owning CanvasRenderer.
	*/
	constructor(renderer) {
		/** Resolution of the active context. */
		this.activeResolution = 1;
		/** The image smoothing property to toggle for this browser. */
		this.smoothProperty = "imageSmoothingEnabled";
		/** Map of Pixi blend modes to canvas composite operations. */
		this.blendModes = mapCanvasBlendModesToPixi();
		/** Current canvas blend mode. */
		this._activeBlendMode = "normal";
		/** Optional projection transform for render targets. */
		this._projTransform = null;
		/** True when external blend mode control is in use. */
		this._outerBlend = false;
		/** Tracks unsupported blend mode warnings to avoid spam. */
		this._warnedBlendModes = /* @__PURE__ */ new Set();
		this._renderer = renderer;
	}
	resolutionChange(resolution) {
		this.activeResolution = resolution;
	}
	/** Initializes the root context and smoothing flag selection. */
	init() {
		const alpha = this._renderer.background.alpha < 1;
		this.rootContext = this._renderer.canvas.getContext("2d", { alpha });
		this.activeContext = this.rootContext;
		this.activeResolution = this._renderer.resolution;
		if (!this.rootContext.imageSmoothingEnabled) {
			const rc = this.rootContext;
			if (rc.webkitImageSmoothingEnabled) this.smoothProperty = "webkitImageSmoothingEnabled";
			else if (rc.mozImageSmoothingEnabled) this.smoothProperty = "mozImageSmoothingEnabled";
			else if (rc.oImageSmoothingEnabled) this.smoothProperty = "oImageSmoothingEnabled";
			else if (rc.msImageSmoothingEnabled) this.smoothProperty = "msImageSmoothingEnabled";
		}
	}
	/**
	* Sets the current transform on the active context.
	* @param transform - Transform to apply.
	* @param roundPixels - Whether to round translation to integers.
	* @param localResolution - Optional local resolution multiplier.
	* @param skipGlobalTransform - If true, skip applying the global world transform matrix.
	*/
	setContextTransform(transform, roundPixels, localResolution, skipGlobalTransform) {
		const globalTransform = skipGlobalTransform ? Matrix.IDENTITY : this._renderer.globalUniforms.globalUniformData?.worldTransformMatrix || Matrix.IDENTITY;
		let mat = tempMatrix$1;
		mat.copyFrom(globalTransform);
		mat.append(transform);
		const proj = this._projTransform;
		const contextResolution = this.activeResolution;
		localResolution = localResolution || contextResolution;
		if (proj) {
			const finalMat = Matrix.shared;
			finalMat.copyFrom(mat);
			finalMat.prepend(proj);
			mat = finalMat;
		}
		if (roundPixels) this.activeContext.setTransform(mat.a * localResolution, mat.b * localResolution, mat.c * localResolution, mat.d * localResolution, mat.tx * contextResolution | 0, mat.ty * contextResolution | 0);
		else this.activeContext.setTransform(mat.a * localResolution, mat.b * localResolution, mat.c * localResolution, mat.d * localResolution, mat.tx * contextResolution, mat.ty * contextResolution);
	}
	/**
	* Clears the current render target, optionally filling with a color.
	* @param clearColor - Color to fill after clearing.
	* @param alpha - Alpha override for the clear color.
	*/
	clear(clearColor, alpha) {
		const context = this.activeContext;
		const renderer = this._renderer;
		context.clearRect(0, 0, renderer.width, renderer.height);
		if (clearColor) {
			const color = Color.shared.setValue(clearColor);
			context.globalAlpha = alpha ?? color.alpha;
			context.fillStyle = color.toHex();
			context.fillRect(0, 0, renderer.width, renderer.height);
			context.globalAlpha = 1;
		}
	}
	/**
	* Sets the active blend mode.
	* @param blendMode - Pixi blend mode.
	*/
	setBlendMode(blendMode) {
		if (this._activeBlendMode === blendMode) return;
		this._activeBlendMode = blendMode;
		this._outerBlend = false;
		const mappedBlend = this.blendModes[blendMode];
		if (!mappedBlend) {
			if (!this._warnedBlendModes.has(blendMode)) {
				console.warn(`CanvasRenderer: blend mode "${blendMode}" is not supported in Canvas2D; falling back to "source-over".`);
				this._warnedBlendModes.add(blendMode);
			}
			this.activeContext.globalCompositeOperation = "source-over";
			return;
		}
		this.activeContext.globalCompositeOperation = mappedBlend;
	}
	/** Releases context references. */
	destroy() {
		this.rootContext = null;
		this.activeContext = null;
		this._warnedBlendModes.clear();
	}
};
/** @ignore */
CanvasContextSystem.extension = {
	type: [ExtensionType.CanvasSystem],
	name: "canvasContext"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/canvas/CanvasLimitsSystem.mjs
var CanvasLimitsSystem = class {
	constructor() {
		this.maxTextures = 16;
		this.maxBatchableTextures = 16;
		this.maxUniformBindings = 0;
		/** Always 0, since the canvas renderer has no uniform buffers */
		this.minUniformBufferOffsetAlignment = 0;
	}
	init() {}
};
/** @ignore */
CanvasLimitsSystem.extension = {
	type: [ExtensionType.CanvasSystem],
	name: "limits"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/canvas/CanvasGraphicsAdaptor.mjs
var emptyCanvasStyle = "#808080";
var tempMatrix = new Matrix();
var tempTextureMatrix = new Matrix();
var tempGradientMatrix = new Matrix();
var tempPatternMatrix = new Matrix();
var tempUvMatrix = new Matrix();
function fillTriangles(context, vertices, indices) {
	context.beginPath();
	for (let i = 0; i < indices.length; i += 3) {
		const i0 = indices[i] * 2;
		const i1 = indices[i + 1] * 2;
		const i2 = indices[i + 2] * 2;
		context.moveTo(vertices[i0], vertices[i0 + 1]);
		context.lineTo(vertices[i1], vertices[i1 + 1]);
		context.lineTo(vertices[i2], vertices[i2 + 1]);
		context.closePath();
	}
	context.fill();
}
function colorToHex(color) {
	return `#${(color & 16777215).toString(16).padStart(6, "0")}`;
}
function buildRoundedRectPath(context, x, y, width, height, radius) {
	radius = Math.max(0, Math.min(radius, Math.min(width, height) / 2));
	context.moveTo(x + radius, y);
	context.lineTo(x + width - radius, y);
	context.quadraticCurveTo(x + width, y, x + width, y + radius);
	context.lineTo(x + width, y + height - radius);
	context.quadraticCurveTo(x + width, y + height, x + width - radius, y + height);
	context.lineTo(x + radius, y + height);
	context.quadraticCurveTo(x, y + height, x, y + height - radius);
	context.lineTo(x, y + radius);
	context.quadraticCurveTo(x, y, x + radius, y);
}
function buildShapePath(context, shape) {
	switch (shape.type) {
		case "rectangle": {
			const rect = shape;
			context.rect(rect.x, rect.y, rect.width, rect.height);
			break;
		}
		case "roundedRectangle": {
			const rect = shape;
			buildRoundedRectPath(context, rect.x, rect.y, rect.width, rect.height, rect.radius);
			break;
		}
		case "circle": {
			const circle = shape;
			context.arc(circle.x, circle.y, circle.radius, 0, Math.PI * 2);
			break;
		}
		case "ellipse": {
			const ellipse = shape;
			if (context.ellipse) context.ellipse(ellipse.x, ellipse.y, ellipse.halfWidth, ellipse.halfHeight, 0, 0, Math.PI * 2);
			else {
				context.save();
				context.translate(ellipse.x, ellipse.y);
				context.scale(ellipse.halfWidth, ellipse.halfHeight);
				context.arc(0, 0, 1, 0, Math.PI * 2);
				context.restore();
			}
			break;
		}
		case "triangle": {
			const tri = shape;
			context.moveTo(tri.x, tri.y);
			context.lineTo(tri.x2, tri.y2);
			context.lineTo(tri.x3, tri.y3);
			context.closePath();
			break;
		}
		default: {
			const poly = shape;
			const points = poly.points;
			if (!points?.length) break;
			context.moveTo(points[0], points[1]);
			for (let i = 2; i < points.length; i += 2) context.lineTo(points[i], points[i + 1]);
			if (poly.closePath) context.closePath();
			break;
		}
	}
}
function addHolePaths(context, holes) {
	if (!holes?.length) return false;
	for (let i = 0; i < holes.length; i++) {
		const hole = holes[i];
		if (!hole?.shape) continue;
		const transform = hole.transform;
		const hasTransform = transform && !transform.isIdentity();
		if (hasTransform) {
			context.save();
			context.transform(transform.a, transform.b, transform.c, transform.d, transform.tx, transform.ty);
		}
		buildShapePath(context, hole.shape);
		if (hasTransform) context.restore();
	}
	return true;
}
function getCanvasStyle(style, tint, textureMatrix, currentTransform) {
	const fill = style.fill;
	if (fill instanceof FillGradient) {
		fill.buildGradient();
		const gradientTexture = fill.texture;
		if (gradientTexture) {
			const pattern = canvasUtils.getTintedPattern(gradientTexture, tint);
			const patternMatrix = textureMatrix ? tempPatternMatrix.copyFrom(textureMatrix).scale(gradientTexture.source.pixelWidth, gradientTexture.source.pixelHeight) : tempPatternMatrix.copyFrom(fill.transform);
			if (currentTransform && !style.textureSpace) patternMatrix.append(currentTransform);
			canvasUtils.applyPatternTransform(pattern, patternMatrix);
			return pattern;
		}
	}
	if (fill instanceof FillPattern) {
		const pattern = canvasUtils.getTintedPattern(fill.texture, tint);
		canvasUtils.applyPatternTransform(pattern, fill.transform, false);
		return pattern;
	}
	const texture = style.texture;
	if (texture && texture !== Texture.WHITE) {
		if (!texture.source.resource) return emptyCanvasStyle;
		const pattern = canvasUtils.getTintedPattern(texture, tint);
		let patternMatrix = style.matrix;
		if (textureMatrix) {
			const { resolution } = texture.source;
			patternMatrix = tempPatternMatrix.copyFrom(textureMatrix);
			if (texture.rotate) {
				const { uvs, orig } = texture;
				patternMatrix.prepend(tempUvMatrix.set(uvs.x1 - uvs.x0, uvs.y1 - uvs.y0, uvs.x3 - uvs.x0, uvs.y3 - uvs.y0, uvs.x0, uvs.y0).invert()).scale(orig.width * resolution, orig.height * resolution);
			} else patternMatrix.scale(texture.source.pixelWidth, texture.source.pixelHeight).translate(-texture.frame.x * resolution, -texture.frame.y * resolution);
		}
		canvasUtils.applyPatternTransform(pattern, patternMatrix);
		return pattern;
	}
	return colorToHex(tint);
}
var CanvasGraphicsAdaptor = class {
	constructor() {
		this.shader = null;
	}
	contextChange(renderer) {}
	execute(graphicsPipe, renderable) {
		const renderer = graphicsPipe.renderer;
		const contextSystem = renderer.canvasContext;
		const context = contextSystem.activeContext;
		const baseTransform = renderable.groupTransform;
		const globalColor = renderer.globalUniforms.globalUniformData?.worldColor ?? 4294967295;
		const groupColorAlpha = renderable.groupColorAlpha;
		const globalAlpha = (globalColor >>> 24 & 255) / 255;
		const groupAlphaValue = (groupColorAlpha >>> 24 & 255) / 255;
		const filterAlpha = renderer.filter?.alphaMultiplier ?? 1;
		const groupAlpha = globalAlpha * groupAlphaValue * filterAlpha;
		if (groupAlpha <= 0) return;
		const globalTint = globalColor & 16777215;
		const groupTintBGR = groupColorAlpha & 16777215;
		const groupTint = bgr2rgb(multiplyHexColors(groupTintBGR, globalTint));
		const roundPixels = renderer._roundPixels | renderable._roundPixels;
		context.save();
		contextSystem.setContextTransform(baseTransform, roundPixels === 1);
		contextSystem.setBlendMode(renderable.groupBlendMode);
		const instructions = renderable.context.instructions;
		for (let i = 0; i < instructions.length; i++) {
			const instruction = instructions[i];
			if (instruction.action === "texture") {
				const data2 = instruction.data;
				const texture = data2.image;
				const source = texture ? canvasUtils.getCanvasSource(texture) : null;
				if (!source) continue;
				const alpha2 = data2.alpha * groupAlpha;
				if (alpha2 <= 0) continue;
				const tint2 = multiplyHexColors(data2.style, groupTint);
				context.globalAlpha = alpha2;
				let drawSource = source;
				if (tint2 !== 16777215) drawSource = canvasUtils.getTintedCanvas({ texture }, tint2);
				const frame = texture.frame;
				const resolution = texture.source._resolution ?? texture.source.resolution ?? 1;
				let sx = frame.x * resolution;
				let sy = frame.y * resolution;
				const sw = frame.width * resolution;
				const sh = frame.height * resolution;
				if (drawSource !== source) {
					sx = 0;
					sy = 0;
				}
				const transform = data2.transform;
				const hasTransform = transform && !transform.isIdentity();
				const rotate = texture.rotate;
				if (hasTransform || rotate) {
					tempMatrix.copyFrom(baseTransform);
					if (hasTransform) tempMatrix.append(transform);
					if (rotate) groupD8.matrixAppendRotationInv(tempMatrix, rotate, data2.dx, data2.dy, data2.dw, data2.dh);
					contextSystem.setContextTransform(tempMatrix, roundPixels === 1);
				} else contextSystem.setContextTransform(baseTransform, roundPixels === 1);
				context.drawImage(drawSource, sx, sy, drawSource === source ? sw : drawSource.width, drawSource === source ? sh : drawSource.height, rotate ? 0 : data2.dx, rotate ? 0 : data2.dy, data2.dw, data2.dh);
				if (hasTransform || rotate) contextSystem.setContextTransform(baseTransform, roundPixels === 1);
				continue;
			}
			const data = instruction.data;
			const shapePath = data?.path?.shapePath;
			if (!shapePath?.shapePrimitives?.length) continue;
			const style = data.style;
			const tint = multiplyHexColors(style.color, groupTint);
			const alpha = style.alpha * groupAlpha;
			if (alpha <= 0) continue;
			const isStroke = instruction.action === "stroke";
			context.globalAlpha = alpha;
			if (isStroke) {
				const strokeStyle = style;
				context.lineWidth = strokeStyle.width;
				context.lineCap = strokeStyle.cap;
				context.lineJoin = strokeStyle.join;
				context.miterLimit = strokeStyle.miterLimit;
			}
			const shapePrimitives = shapePath.shapePrimitives;
			if (!isStroke && data.hole?.shapePath?.shapePrimitives?.length) {
				const lastShape = shapePrimitives[shapePrimitives.length - 1];
				lastShape.holes = data.hole.shapePath.shapePrimitives;
			}
			for (let j = 0; j < shapePrimitives.length; j++) {
				const primitive = shapePrimitives[j];
				if (!primitive?.shape) continue;
				const transform = primitive.transform;
				const hasTransform = transform && !transform.isIdentity();
				const hasTexture = style.texture && style.texture !== Texture.WHITE;
				const textureTransform = style.textureSpace === "global" ? transform : null;
				const canvasStyle = getCanvasStyle(style, tint, hasTexture ? generateTextureMatrix(tempTextureMatrix, style, primitive.shape, textureTransform) : null, hasTransform ? tempGradientMatrix.copyFrom(baseTransform).append(transform) : baseTransform);
				if (hasTransform) {
					context.save();
					context.transform(transform.a, transform.b, transform.c, transform.d, transform.tx, transform.ty);
				}
				if (isStroke) {
					const strokeStyle = style;
					if (strokeStyle.alignment !== .5 && !strokeStyle.pixelLine) {
						const points = [];
						const vertices = [];
						const indices = [];
						if (shapeBuilders[primitive.shape.type]?.build(primitive.shape, points)) {
							buildLine(points, strokeStyle, false, primitive.shape.closePath ?? true, vertices, indices);
							context.fillStyle = canvasStyle;
							fillTriangles(context, vertices, indices);
						} else {
							context.strokeStyle = canvasStyle;
							context.beginPath();
							buildShapePath(context, primitive.shape);
							context.stroke();
						}
					} else {
						context.strokeStyle = canvasStyle;
						context.beginPath();
						buildShapePath(context, primitive.shape);
						context.stroke();
					}
				} else {
					context.fillStyle = canvasStyle;
					context.beginPath();
					buildShapePath(context, primitive.shape);
					if (addHolePaths(context, primitive.holes)) context.fill("evenodd");
					else context.fill();
				}
				if (hasTransform) context.restore();
			}
		}
		context.restore();
	}
	destroy() {
		this.shader = null;
	}
};
/** @ignore */
CanvasGraphicsAdaptor.extension = {
	type: [ExtensionType.CanvasPipesAdaptor],
	name: "graphics"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/canvas/renderTarget/CanvasRenderTargetAdaptor.mjs
var CanvasRenderTargetAdaptor = class {
	/**
	* Initializes the adaptor.
	* @param renderer - Canvas renderer instance.
	* @param renderTargetSystem - The render target system.
	* @advanced
	*/
	init(renderer, renderTargetSystem) {
		this._renderer = renderer;
		this._renderTargetSystem = renderTargetSystem;
	}
	/**
	* Creates a GPU render target for canvas.
	* @param renderTarget - Render target to initialize.
	* @advanced
	*/
	initGpuRenderTarget(renderTarget) {
		const colorTexture = renderTarget.colorTexture;
		const { canvas, context } = this._ensureCanvas(colorTexture);
		return {
			canvas,
			context,
			width: canvas.width,
			height: canvas.height
		};
	}
	/**
	* Resizes the backing canvas for a render target.
	* @param renderTarget - Render target to resize.
	* @advanced
	*/
	resizeGpuRenderTarget(renderTarget) {
		const colorTexture = renderTarget.colorTexture;
		const { canvas } = this._ensureCanvas(colorTexture);
		canvas.width = renderTarget.pixelWidth;
		canvas.height = renderTarget.pixelHeight;
	}
	/**
	* Starts a render pass on the canvas target.
	* @param renderTarget - Target to render to.
	* @param clear - Clear mode.
	* @param clearColor - Optional clear color.
	* @param viewport - Optional viewport.
	* @advanced
	*/
	startRenderPass(renderTarget, clear, clearColor, viewport) {
		const gpuRenderTarget = this._renderTargetSystem.getGpuRenderTarget(renderTarget);
		this._renderer.canvasContext.activeContext = gpuRenderTarget.context;
		this._renderer.canvasContext.activeResolution = renderTarget.resolution;
		if (clear) this.clear(renderTarget, clear, clearColor, viewport);
	}
	/**
	* Clears the render target.
	* @param renderTarget - Target to clear.
	* @param _clear - Clear mode (unused).
	* @param clearColor - Optional clear color.
	* @param viewport - Optional viewport rectangle.
	* @advanced
	*/
	clear(renderTarget, _clear, clearColor, viewport) {
		const context = this._renderTargetSystem.getGpuRenderTarget(renderTarget).context;
		const bounds = viewport || {
			x: 0,
			y: 0,
			width: renderTarget.pixelWidth,
			height: renderTarget.pixelHeight
		};
		context.setTransform(1, 0, 0, 1, 0, 0);
		context.clearRect(bounds.x, bounds.y, bounds.width, bounds.height);
		if (clearColor) {
			const color = Color.shared.setValue(clearColor);
			if (color.alpha > 0) {
				context.globalAlpha = color.alpha;
				context.fillStyle = color.toHex();
				context.fillRect(bounds.x, bounds.y, bounds.width, bounds.height);
				context.globalAlpha = 1;
			}
		}
	}
	/**
	* Finishes the render pass (no-op for canvas).
	* @advanced
	*/
	finishRenderPass() {}
	/**
	* Copies a render target into a texture source.
	* @param {RenderTarget} sourceRenderSurfaceTexture - Source render target.
	* @param {Texture} destinationTexture - Destination texture.
	* @param {object} originSrc - Source origin.
	* @param {number} originSrc.x - Source x origin.
	* @param {number} originSrc.y - Source y origin.
	* @param {object} size - Copy size.
	* @param {number} size.width - Copy width.
	* @param {number} size.height - Copy height.
	* @param {object} [originDest] - Destination origin.
	* @param {number} originDest.x - Destination x origin.
	* @param {number} originDest.y - Destination y origin.
	* @advanced
	*/
	copyToTexture(sourceRenderSurfaceTexture, destinationTexture, originSrc, size, originDest) {
		const sourceCanvas = this._renderTargetSystem.getGpuRenderTarget(sourceRenderSurfaceTexture).canvas;
		const destSource = destinationTexture.source;
		const { context } = this._ensureCanvas(destSource);
		const dx = originDest?.x ?? 0;
		const dy = originDest?.y ?? 0;
		context.drawImage(sourceCanvas, originSrc.x, originSrc.y, size.width, size.height, dx, dy, size.width, size.height);
		destSource.update();
		return destinationTexture;
	}
	/**
	* Copies the depth attachment of a render target into a texture (not supported in canvas).
	* @param _source - Source render target.
	* @param _destination - Destination depth/stencil texture.
	* @param _originSrc - Source origin of the copy.
	* @param _originSrc.x
	* @param _originSrc.y
	* @param _size - Size of the copy.
	* @param _size.width
	* @param _size.height
	* @param _originDest - Destination origin of the copy.
	* @param _originDest.x
	* @param _originDest.y
	* @advanced
	*/
	copyDepthTexture(_source, _destination, _originSrc, _size, _originDest) {
		warn("[CanvasRenderTargetAdaptor] copyDepthTexture is not supported in the canvas renderer");
	}
	/**
	* Destroys a GPU render target (no-op for canvas).
	* @param _gpuRenderTarget - Target to destroy.
	* @advanced
	*/
	destroyGpuRenderTarget(_gpuRenderTarget) {}
	_ensureCanvas(source) {
		let canvas = source.resource;
		if (!canvas || !CanvasSource.test(canvas)) {
			canvas = DOMAdapter.get().createCanvas(source.pixelWidth, source.pixelHeight);
			source.resource = canvas;
		}
		if (canvas.width !== source.pixelWidth || canvas.height !== source.pixelHeight) {
			canvas.width = source.pixelWidth;
			canvas.height = source.pixelHeight;
		}
		const context = canvas.getContext("2d");
		return {
			canvas,
			context
		};
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/canvas/renderTarget/CanvasRenderTargetSystem.mjs
var CanvasRenderTargetSystem = class extends RenderTargetSystem {
	constructor(renderer) {
		super(renderer);
		this.adaptor = new CanvasRenderTargetAdaptor();
		this.adaptor.init(renderer, this);
	}
};
/** @ignore */
CanvasRenderTargetSystem.extension = {
	type: [ExtensionType.CanvasSystem],
	name: "renderTarget"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/canvas/texture/CanvasTextureSystem.mjs
var CanvasTextureSystem = class {
	/**
	* @param renderer - The owning CanvasRenderer.
	*/
	constructor(renderer) {}
	/** Initializes the system (no-op for canvas). */
	init() {}
	/**
	* Initializes a texture source (no-op for canvas).
	* @param _source - Texture source.
	*/
	initSource(_source) {}
	/**
	* Creates a canvas containing the texture's frame.
	* @param texture - Texture to render.
	*/
	generateCanvas(texture) {
		const canvas = DOMAdapter.get().createCanvas();
		const context = canvas.getContext("2d");
		const source = canvasUtils.getCanvasSource(texture);
		if (!source) return canvas;
		const frame = texture.frame;
		const resolution = texture.source._resolution ?? texture.source.resolution ?? 1;
		const sx = frame.x * resolution;
		const sy = frame.y * resolution;
		const sw = frame.width * resolution;
		const sh = frame.height * resolution;
		canvas.width = Math.ceil(sw);
		canvas.height = Math.ceil(sh);
		context.drawImage(source, sx, sy, sw, sh, 0, 0, sw, sh);
		return canvas;
	}
	/**
	* Reads pixel data from a texture.
	* @param texture - Texture to read.
	*/
	getPixels(texture) {
		const canvas = this.generateCanvas(texture);
		return {
			pixels: canvas.getContext("2d", { willReadFrequently: true }).getImageData(0, 0, canvas.width, canvas.height).data,
			width: canvas.width,
			height: canvas.height
		};
	}
	/** Destroys the system (no-op for canvas). */
	destroy() {}
};
/** @ignore */
CanvasTextureSystem.extension = {
	type: [ExtensionType.CanvasSystem],
	name: "texture"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/canvas/CanvasRenderer.mjs
var CanvasRenderer_exports = /* @__PURE__ */ __exportAll({ CanvasRenderer: () => CanvasRenderer });
var DefaultCanvasSystems = [
	...SharedSystems,
	CanvasContextSystem,
	CanvasLimitsSystem,
	CanvasTextureSystem,
	CanvasRenderTargetSystem
];
var DefaultCanvasPipes = [
	BlendModePipe,
	BatcherPipe,
	SpritePipe,
	RenderGroupPipe,
	AlphaMaskPipe,
	CanvasStencilMaskPipe,
	CanvasColorMaskPipe,
	CustomRenderPipe
];
var DefaultCanvasAdapters = [CanvasBatchAdaptor, CanvasGraphicsAdaptor];
var systems$2 = [];
var renderPipes$2 = [];
var renderPipeAdaptors$2 = [];
var loaders$2 = [];
extensions.handleByNamedList(ExtensionType.CanvasSystem, systems$2);
extensions.handleByNamedList(ExtensionType.CanvasPipes, renderPipes$2);
extensions.handleByNamedList(ExtensionType.CanvasPipesAdaptor, renderPipeAdaptors$2);
extensions.handleByNamedList(ExtensionType.CanvasLoader, loaders$2);
extensions.add(...DefaultCanvasSystems, ...DefaultCanvasPipes, ...DefaultCanvasAdapters);
var CanvasRenderer = class extends AbstractRenderer {
	constructor() {
		const systemConfig = {
			name: "canvas",
			type: RendererType.CANVAS,
			systems: systems$2,
			renderPipes: renderPipes$2,
			renderPipeAdaptors: renderPipeAdaptors$2,
			loaders: loaders$2
		};
		super(systemConfig);
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/buffer/const.mjs
var BUFFER_TYPE = /* @__PURE__ */ ((BUFFER_TYPE2) => {
	BUFFER_TYPE2[BUFFER_TYPE2["ELEMENT_ARRAY_BUFFER"] = 34963] = "ELEMENT_ARRAY_BUFFER";
	BUFFER_TYPE2[BUFFER_TYPE2["ARRAY_BUFFER"] = 34962] = "ARRAY_BUFFER";
	BUFFER_TYPE2[BUFFER_TYPE2["UNIFORM_BUFFER"] = 35345] = "UNIFORM_BUFFER";
	return BUFFER_TYPE2;
})(BUFFER_TYPE || {});
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/buffer/GlBuffer.mjs
var GlBuffer = class {
	constructor(buffer, type) {
		this.buffer = buffer || null;
		this.updateID = -1;
		this.byteLength = -1;
		this.type = type;
	}
	destroy() {
		this.buffer = null;
		this.updateID = -1;
		this.byteLength = -1;
		this.type = -1;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/buffer/GlBufferSystem.mjs
var GlBufferSystem = class {
	/**
	* @param {Renderer} renderer - The renderer this System works for.
	*/
	constructor(renderer) {
		/**
		* What each uniform buffer binding slot holds, so an unchanged binding is not sent again.
		* A whole-buffer binding records a size of -1.
		*/
		this._boundBuffers = [];
		this._boundOffsets = [];
		this._boundSizes = [];
		this._renderer = renderer;
		this._managedBuffers = new GCManagedHash({
			renderer,
			type: "resource",
			onUnload: this.onBufferUnload.bind(this),
			name: "glBuffer"
		});
	}
	/** @ignore */
	destroy() {
		this._managedBuffers.destroy();
		this._renderer = null;
		this._gl = null;
		this._boundBuffers.length = 0;
	}
	/** Sets up the renderer context and necessary buffers. */
	contextChange() {
		this._gl = this._renderer.gl;
		this.destroyAll(true);
		this._boundBuffers.length = 0;
	}
	getGlBuffer(buffer) {
		buffer._gcLastUsed = this._renderer.gc.now;
		return buffer._gpuData[this._renderer.uid] || this.createGLBuffer(buffer);
	}
	/**
	* This binds specified buffer. On first run, it will create the webGL buffers for the context too
	* @param buffer - the buffer to bind to the renderer
	*/
	bind(buffer) {
		const { _gl: gl } = this;
		const glBuffer = this.getGlBuffer(buffer);
		gl.bindBuffer(glBuffer.type, glBuffer.buffer);
	}
	/**
	* Binds a whole uniform buffer to a binding slot.
	*
	* A cache is used so a buffer will not be bound again if already bound.
	* @param glBuffer - the buffer to bind
	* @param index - the binding slot to bind it to.
	*/
	bindBufferBase(glBuffer, index) {
		if (this._boundBuffers[index] === glBuffer && this._boundSizes[index] === -1) return;
		this._boundBuffers[index] = glBuffer;
		this._boundOffsets[index] = 0;
		this._boundSizes[index] = -1;
		this._gl.bindBufferBase(this._gl.UNIFORM_BUFFER, index, glBuffer.buffer);
	}
	/**
	* Binds part of a uniform buffer to a binding slot, so it is read from the offset supplied rather than 0.
	*
	* A cache is used so a range will not be bound again if already bound.
	* @param glBuffer - the buffer to bind, which must have been uploaded
	* @param index - the binding slot to bind it to, defaults to 0
	* @param offset - the byte offset to bind at, defaults to 0. Must be a multiple of
	* `renderer.limits.minUniformBufferOffsetAlignment`.
	* @param size - the number of bytes to bind, defaults to the rest of the buffer after `offset`
	*/
	bindBufferRange(glBuffer, index = 0, offset = 0, size) {
		size ?? (size = glBuffer.byteLength - offset);
		if (this._boundBuffers[index] === glBuffer && this._boundOffsets[index] === offset && this._boundSizes[index] === size) return;
		this._boundBuffers[index] = glBuffer;
		this._boundOffsets[index] = offset;
		this._boundSizes[index] = size;
		this._gl.bindBufferRange(this._gl.UNIFORM_BUFFER, index, glBuffer.buffer, offset, size);
	}
	/**
	* Will ensure the data in the buffer is uploaded to the GPU.
	*
	* Runs on each `update` event of a vertex or uniform buffer once it has a `GlBuffer`, and when a geometry
	* or uniform block that uses the buffer is bound. The second call for one update is a no-op.
	* @param {Buffer} buffer - the buffer to update
	*/
	updateBuffer(buffer) {
		const glBuffer = this.getGlBuffer(buffer);
		this._upload(buffer, glBuffer, glBuffer.type);
		return glBuffer;
	}
	/**
	* Uploads the buffer's latest update through `target`, if it has not been uploaded yet.
	* @param buffer - the buffer to upload
	* @param glBuffer - its `GlBuffer`
	* @param target - the binding point to upload through
	*/
	_upload(buffer, glBuffer, target) {
		const { _gl: gl } = this;
		if (buffer._updateID === glBuffer.updateID) return;
		glBuffer.updateID = buffer._updateID;
		gl.bindBuffer(target, glBuffer.buffer);
		const data = buffer.data;
		const drawType = buffer.descriptor.usage & BufferUsage.STATIC ? gl.STATIC_DRAW : gl.DYNAMIC_DRAW;
		if (data) {
			if (glBuffer.byteLength >= data.byteLength) {
				const start = buffer._updateOffset / data.BYTES_PER_ELEMENT;
				const length = (buffer._updateSize || data.byteLength) / data.BYTES_PER_ELEMENT;
				if (this._renderer.context.webGLVersion === 2) gl.bufferSubData(target, buffer._updateOffset, data, start, length);
				else gl.bufferSubData(target, buffer._updateOffset, length === data.length ? data : data.subarray(start, start + length));
			} else {
				glBuffer.byteLength = data.byteLength;
				gl.bufferData(target, data, drawType);
			}
		} else {
			glBuffer.byteLength = buffer.descriptor.size;
			gl.bufferData(target, glBuffer.byteLength, drawType);
		}
	}
	/**
	* dispose all WebGL resources of all managed buffers
	* @param contextLost
	*/
	destroyAll(contextLost = false) {
		this._managedBuffers.removeAll(contextLost);
	}
	onBufferUnload(buffer, contextLost = false) {
		buffer.off("update", this.updateBuffer, this);
		buffer.off("update", this._updateIndexBuffer, this);
		const glBuffer = buffer._gpuData[this._renderer.uid];
		if (!glBuffer) return;
		if (!contextLost) this._gl.deleteBuffer(glBuffer.buffer);
	}
	/**
	* creates and attaches a GLBuffer object tied to the current context.
	* @param buffer
	* @protected
	*/
	createGLBuffer(buffer) {
		const { _gl: gl } = this;
		let type = BUFFER_TYPE.ARRAY_BUFFER;
		if (buffer.descriptor.usage & BufferUsage.INDEX) type = BUFFER_TYPE.ELEMENT_ARRAY_BUFFER;
		else if (buffer.descriptor.usage & BufferUsage.UNIFORM) type = BUFFER_TYPE.UNIFORM_BUFFER;
		const glBuffer = new GlBuffer(gl.createBuffer(), type);
		buffer._gpuData[this._renderer.uid] = glBuffer;
		if (this._managedBuffers.add(buffer)) {
			if (type === BUFFER_TYPE.ELEMENT_ARRAY_BUFFER) buffer.on("update", this._updateIndexBuffer, this);
			else buffer.on("update", this.updateBuffer, this);
		}
		return glBuffer;
	}
	/**
	* Uploads an index buffer's update without changing any vertex array's index buffer.
	*
	* ELEMENT_ARRAY_BUFFER is vertex array state, so binding an index buffer there to upload it would make it
	* the index buffer of whichever vertex array is bound. WebGL2 uploads through COPY_WRITE_BUFFER instead,
	* which no vertex array reads. WebGL1 has no copy target, so it unbinds the vertex array first, and the
	* next `geometry.bind()` binds its own again.
	* @param buffer - the index buffer that was updated
	*/
	_updateIndexBuffer(buffer) {
		const glBuffer = this.getGlBuffer(buffer);
		if (glBuffer.byteLength < 0) return;
		if (this._renderer.context.webGLVersion === 2) {
			this._upload(buffer, glBuffer, this._gl.COPY_WRITE_BUFFER);
			return;
		}
		if (this._renderer.geometry._activeVao) this._renderer.geometry.resetState();
		this._upload(buffer, glBuffer, glBuffer.type);
	}
	resetState() {
		this._boundBuffers.length = 0;
	}
};
/** @ignore */
GlBufferSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "buffer"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/context/GlContextSystem.mjs
var _GlContextSystem = class _GlContextSystem {
	/** @param renderer - The renderer this System works for. */
	constructor(renderer) {
		/**
		* Features supported by current renderer.
		* @type {object}
		* @readonly
		*/
		this.supports = {
			/** Support for 32-bit indices buffer. */
			uint32Indices: true,
			/** Support for UniformBufferObjects */
			uniformBufferObject: true,
			/** Support for VertexArrayObjects */
			vertexArrayObject: true,
			/** Support for SRGB texture format */
			srgbTextures: true,
			/** Support for wrapping modes if a texture is non-power of two */
			nonPowOf2wrapping: true,
			/** Support for MSAA (antialiasing of dynamic textures) */
			msaa: true,
			/** Support for mipmaps if a texture is non-power of two */
			nonPowOf2mipmaps: true
		};
		this._renderer = renderer;
		this.extensions = /* @__PURE__ */ Object.create(null);
		this.handleContextLost = this.handleContextLost.bind(this);
		this.handleContextRestored = this.handleContextRestored.bind(this);
	}
	/**
	* `true` if the context is lost
	* @readonly
	*/
	get isLost() {
		return !this.gl || this.gl.isContextLost();
	}
	/**
	* Handles the context change event.
	* @param {WebGLRenderingContext} gl - New WebGL context.
	*/
	contextChange(gl) {
		this.gl = gl;
		this._renderer.gl = gl;
	}
	init(options) {
		options = {
			..._GlContextSystem.defaultOptions,
			...options
		};
		let multiView = this.multiView = options.multiView;
		if (options.context && multiView) {
			warn("Renderer created with both a context and multiview enabled. Disabling multiView as both cannot work together.");
			multiView = false;
		}
		if (multiView) this.canvas = DOMAdapter.get().createCanvas(this._renderer.canvas.width, this._renderer.canvas.height);
		else this.canvas = this._renderer.view.canvas;
		if (options.context) this.initFromContext(options.context);
		else {
			const alpha = this._renderer.background.alpha < 1;
			const premultipliedAlpha = options.premultipliedAlpha ?? true;
			const antialias = options.antialias && !this._renderer.backBuffer.useBackBuffer;
			this.createContext(options.preferWebGLVersion, {
				alpha,
				premultipliedAlpha,
				antialias,
				stencil: true,
				preserveDrawingBuffer: options.preserveDrawingBuffer,
				powerPreference: options.powerPreference ?? "default"
			});
		}
	}
	ensureCanvasSize(targetCanvas) {
		if (!this.multiView) {
			if (targetCanvas !== this.canvas) warn("multiView is disabled, but targetCanvas is not the main canvas");
			return;
		}
		const { canvas } = this;
		if (canvas.width < targetCanvas.width || canvas.height < targetCanvas.height) {
			canvas.width = Math.max(targetCanvas.width, targetCanvas.width);
			canvas.height = Math.max(targetCanvas.height, targetCanvas.height);
		}
	}
	/**
	* Initializes the context.
	* @protected
	* @param {WebGLRenderingContext} gl - WebGL context
	*/
	initFromContext(gl) {
		this.gl = gl;
		this.webGLVersion = gl instanceof DOMAdapter.get().getWebGLRenderingContext() ? 1 : 2;
		this.getExtensions();
		this.validateContext(gl);
		this._renderer.runners.contextChange.emit(gl);
		const element = this._renderer.view.canvas;
		element.addEventListener("webglcontextlost", this.handleContextLost, false);
		element.addEventListener("webglcontextrestored", this.handleContextRestored, false);
	}
	/**
	* Initialize from context options
	* @protected
	* @see https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/getContext
	* @param preferWebGLVersion
	* @param {object} options - context attributes
	*/
	createContext(preferWebGLVersion, options) {
		let gl;
		const canvas = this.canvas;
		if (preferWebGLVersion === 2) gl = canvas.getContext("webgl2", options);
		if (!gl) {
			gl = canvas.getContext("webgl", options);
			if (!gl) throw new Error("This browser does not support WebGL. Try using the canvas renderer");
		}
		this.gl = gl;
		this.initFromContext(this.gl);
	}
	/** Auto-populate the {@link GlContextSystem.extensions extensions}. */
	getExtensions() {
		const { gl } = this;
		const common = {
			anisotropicFiltering: gl.getExtension("EXT_texture_filter_anisotropic"),
			floatTextureLinear: gl.getExtension("OES_texture_float_linear"),
			s3tc: gl.getExtension("WEBGL_compressed_texture_s3tc"),
			s3tc_sRGB: gl.getExtension("WEBGL_compressed_texture_s3tc_srgb"),
			etc: gl.getExtension("WEBGL_compressed_texture_etc"),
			etc1: gl.getExtension("WEBGL_compressed_texture_etc1"),
			pvrtc: gl.getExtension("WEBGL_compressed_texture_pvrtc") || gl.getExtension("WEBKIT_WEBGL_compressed_texture_pvrtc"),
			atc: gl.getExtension("WEBGL_compressed_texture_atc"),
			astc: gl.getExtension("WEBGL_compressed_texture_astc"),
			bptc: gl.getExtension("EXT_texture_compression_bptc"),
			rgtc: gl.getExtension("EXT_texture_compression_rgtc"),
			loseContext: gl.getExtension("WEBGL_lose_context")
		};
		if (this.webGLVersion === 1) this.extensions = {
			...common,
			drawBuffers: gl.getExtension("WEBGL_draw_buffers"),
			depthTexture: gl.getExtension("WEBGL_depth_texture"),
			vertexArrayObject: gl.getExtension("OES_vertex_array_object") || gl.getExtension("MOZ_OES_vertex_array_object") || gl.getExtension("WEBKIT_OES_vertex_array_object"),
			uint32ElementIndex: gl.getExtension("OES_element_index_uint"),
			floatTexture: gl.getExtension("OES_texture_float"),
			floatTextureLinear: gl.getExtension("OES_texture_float_linear"),
			textureHalfFloat: gl.getExtension("OES_texture_half_float"),
			textureHalfFloatLinear: gl.getExtension("OES_texture_half_float_linear"),
			vertexAttribDivisorANGLE: gl.getExtension("ANGLE_instanced_arrays"),
			srgb: gl.getExtension("EXT_sRGB")
		};
		else {
			this.extensions = {
				...common,
				colorBufferFloat: gl.getExtension("EXT_color_buffer_float")
			};
			const provokeExt = gl.getExtension("WEBGL_provoking_vertex");
			if (provokeExt) provokeExt.provokingVertexWEBGL(provokeExt.FIRST_VERTEX_CONVENTION_WEBGL);
		}
	}
	/**
	* Handles a lost webgl context
	* @param {WebGLContextEvent} event - The context lost event.
	*/
	handleContextLost(event) {
		event.preventDefault();
		if (this._contextLossForced) {
			this._contextLossForced = false;
			setTimeout(() => {
				if (this.gl.isContextLost()) this.extensions.loseContext?.restoreContext();
			}, 0);
		}
	}
	/** Handles a restored webgl context. */
	handleContextRestored() {
		this.getExtensions();
		this._renderer.runners.contextChange.emit(this.gl);
	}
	destroy() {
		const element = this._renderer.view.canvas;
		this._renderer = null;
		element.removeEventListener("webglcontextlost", this.handleContextLost);
		element.removeEventListener("webglcontextrestored", this.handleContextRestored);
		this.gl.useProgram(null);
		this.extensions.loseContext?.loseContext();
	}
	/**
	* this function can be called to force a webGL context loss
	* this will release all resources on the GPU.
	* Useful if you need to put Pixi to sleep, and save some GPU memory
	*
	* As soon as render is called - all resources will be created again.
	*/
	forceContextLoss() {
		this.extensions.loseContext?.loseContext();
		this._contextLossForced = true;
	}
	/**
	* Validate context.
	* @param {WebGLRenderingContext} gl - Render context.
	*/
	validateContext(gl) {
		const attributes = gl.getContextAttributes();
		if (attributes && !attributes.stencil) warn("Provided WebGL context does not have a stencil buffer, masks may not render correctly");
		const supports = this.supports;
		const isWebGl2 = this.webGLVersion === 2;
		const extensions = this.extensions;
		supports.uint32Indices = isWebGl2 || !!extensions.uint32ElementIndex;
		supports.uniformBufferObject = isWebGl2;
		supports.vertexArrayObject = isWebGl2 || !!extensions.vertexArrayObject;
		supports.srgbTextures = isWebGl2 || !!extensions.srgb;
		supports.nonPowOf2wrapping = isWebGl2;
		supports.nonPowOf2mipmaps = isWebGl2;
		supports.msaa = isWebGl2;
		if (!supports.uint32Indices) warn("Provided WebGL context does not support 32 index buffer, large scenes may not render correctly");
	}
};
/** @ignore */
_GlContextSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "context"
};
/** The default options for the system. */
_GlContextSystem.defaultOptions = {
	/**
	* {@link WebGLOptions.context}
	* @default null
	*/
	context: null,
	/**
	* {@link WebGLOptions.premultipliedAlpha}
	* @default true
	*/
	premultipliedAlpha: true,
	/**
	* {@link WebGLOptions.preserveDrawingBuffer}
	* @default false
	*/
	preserveDrawingBuffer: false,
	/**
	* {@link WebGLOptions.powerPreference}
	* @default default
	*/
	powerPreference: void 0,
	/**
	* {@link WebGLOptions.webGLVersion}
	* @default 2
	*/
	preferWebGLVersion: 2,
	/**
	* {@link WebGLOptions.multiView}
	* @default false
	*/
	multiView: false
};
var GlContextSystem = _GlContextSystem;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/const.mjs
var GL_FORMATS = /* @__PURE__ */ ((GL_FORMATS2) => {
	GL_FORMATS2[GL_FORMATS2["RGBA"] = 6408] = "RGBA";
	GL_FORMATS2[GL_FORMATS2["RGB"] = 6407] = "RGB";
	GL_FORMATS2[GL_FORMATS2["RG"] = 33319] = "RG";
	GL_FORMATS2[GL_FORMATS2["RED"] = 6403] = "RED";
	GL_FORMATS2[GL_FORMATS2["RGBA_INTEGER"] = 36249] = "RGBA_INTEGER";
	GL_FORMATS2[GL_FORMATS2["RGB_INTEGER"] = 36248] = "RGB_INTEGER";
	GL_FORMATS2[GL_FORMATS2["RG_INTEGER"] = 33320] = "RG_INTEGER";
	GL_FORMATS2[GL_FORMATS2["RED_INTEGER"] = 36244] = "RED_INTEGER";
	GL_FORMATS2[GL_FORMATS2["ALPHA"] = 6406] = "ALPHA";
	GL_FORMATS2[GL_FORMATS2["LUMINANCE"] = 6409] = "LUMINANCE";
	GL_FORMATS2[GL_FORMATS2["LUMINANCE_ALPHA"] = 6410] = "LUMINANCE_ALPHA";
	GL_FORMATS2[GL_FORMATS2["DEPTH_COMPONENT"] = 6402] = "DEPTH_COMPONENT";
	GL_FORMATS2[GL_FORMATS2["DEPTH_STENCIL"] = 34041] = "DEPTH_STENCIL";
	return GL_FORMATS2;
})(GL_FORMATS || {});
var GL_TARGETS = /* @__PURE__ */ ((GL_TARGETS2) => {
	GL_TARGETS2[GL_TARGETS2["TEXTURE_2D"] = 3553] = "TEXTURE_2D";
	GL_TARGETS2[GL_TARGETS2["TEXTURE_CUBE_MAP"] = 34067] = "TEXTURE_CUBE_MAP";
	GL_TARGETS2[GL_TARGETS2["TEXTURE_2D_ARRAY"] = 35866] = "TEXTURE_2D_ARRAY";
	GL_TARGETS2[GL_TARGETS2["TEXTURE_3D"] = 32879] = "TEXTURE_3D";
	GL_TARGETS2[GL_TARGETS2["TEXTURE_CUBE_MAP_POSITIVE_X"] = 34069] = "TEXTURE_CUBE_MAP_POSITIVE_X";
	GL_TARGETS2[GL_TARGETS2["TEXTURE_CUBE_MAP_NEGATIVE_X"] = 34070] = "TEXTURE_CUBE_MAP_NEGATIVE_X";
	GL_TARGETS2[GL_TARGETS2["TEXTURE_CUBE_MAP_POSITIVE_Y"] = 34071] = "TEXTURE_CUBE_MAP_POSITIVE_Y";
	GL_TARGETS2[GL_TARGETS2["TEXTURE_CUBE_MAP_NEGATIVE_Y"] = 34072] = "TEXTURE_CUBE_MAP_NEGATIVE_Y";
	GL_TARGETS2[GL_TARGETS2["TEXTURE_CUBE_MAP_POSITIVE_Z"] = 34073] = "TEXTURE_CUBE_MAP_POSITIVE_Z";
	GL_TARGETS2[GL_TARGETS2["TEXTURE_CUBE_MAP_NEGATIVE_Z"] = 34074] = "TEXTURE_CUBE_MAP_NEGATIVE_Z";
	return GL_TARGETS2;
})(GL_TARGETS || {});
var GL_TYPES = /* @__PURE__ */ ((GL_TYPES2) => {
	GL_TYPES2[GL_TYPES2["UNSIGNED_BYTE"] = 5121] = "UNSIGNED_BYTE";
	GL_TYPES2[GL_TYPES2["UNSIGNED_SHORT"] = 5123] = "UNSIGNED_SHORT";
	GL_TYPES2[GL_TYPES2["UNSIGNED_SHORT_5_6_5"] = 33635] = "UNSIGNED_SHORT_5_6_5";
	GL_TYPES2[GL_TYPES2["UNSIGNED_SHORT_4_4_4_4"] = 32819] = "UNSIGNED_SHORT_4_4_4_4";
	GL_TYPES2[GL_TYPES2["UNSIGNED_SHORT_5_5_5_1"] = 32820] = "UNSIGNED_SHORT_5_5_5_1";
	GL_TYPES2[GL_TYPES2["UNSIGNED_INT"] = 5125] = "UNSIGNED_INT";
	GL_TYPES2[GL_TYPES2["UNSIGNED_INT_10F_11F_11F_REV"] = 35899] = "UNSIGNED_INT_10F_11F_11F_REV";
	GL_TYPES2[GL_TYPES2["UNSIGNED_INT_2_10_10_10_REV"] = 33640] = "UNSIGNED_INT_2_10_10_10_REV";
	GL_TYPES2[GL_TYPES2["UNSIGNED_INT_24_8"] = 34042] = "UNSIGNED_INT_24_8";
	GL_TYPES2[GL_TYPES2["UNSIGNED_INT_5_9_9_9_REV"] = 35902] = "UNSIGNED_INT_5_9_9_9_REV";
	GL_TYPES2[GL_TYPES2["BYTE"] = 5120] = "BYTE";
	GL_TYPES2[GL_TYPES2["SHORT"] = 5122] = "SHORT";
	GL_TYPES2[GL_TYPES2["INT"] = 5124] = "INT";
	GL_TYPES2[GL_TYPES2["FLOAT"] = 5126] = "FLOAT";
	GL_TYPES2[GL_TYPES2["FLOAT_32_UNSIGNED_INT_24_8_REV"] = 36269] = "FLOAT_32_UNSIGNED_INT_24_8_REV";
	GL_TYPES2[GL_TYPES2["HALF_FLOAT"] = 36193] = "HALF_FLOAT";
	return GL_TYPES2;
})(GL_TYPES || {});
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/geometry/utils/getGlTypeFromFormat.mjs
var infoMap = {
	uint8x2: GL_TYPES.UNSIGNED_BYTE,
	uint8x4: GL_TYPES.UNSIGNED_BYTE,
	sint8x2: GL_TYPES.BYTE,
	sint8x4: GL_TYPES.BYTE,
	unorm8x2: GL_TYPES.UNSIGNED_BYTE,
	unorm8x4: GL_TYPES.UNSIGNED_BYTE,
	snorm8x2: GL_TYPES.BYTE,
	snorm8x4: GL_TYPES.BYTE,
	uint16x2: GL_TYPES.UNSIGNED_SHORT,
	uint16x4: GL_TYPES.UNSIGNED_SHORT,
	sint16x2: GL_TYPES.SHORT,
	sint16x4: GL_TYPES.SHORT,
	unorm16x2: GL_TYPES.UNSIGNED_SHORT,
	unorm16x4: GL_TYPES.UNSIGNED_SHORT,
	snorm16x2: GL_TYPES.SHORT,
	snorm16x4: GL_TYPES.SHORT,
	float16x2: GL_TYPES.HALF_FLOAT,
	float16x4: GL_TYPES.HALF_FLOAT,
	float32: GL_TYPES.FLOAT,
	float32x2: GL_TYPES.FLOAT,
	float32x3: GL_TYPES.FLOAT,
	float32x4: GL_TYPES.FLOAT,
	uint32: GL_TYPES.UNSIGNED_INT,
	uint32x2: GL_TYPES.UNSIGNED_INT,
	uint32x3: GL_TYPES.UNSIGNED_INT,
	uint32x4: GL_TYPES.UNSIGNED_INT,
	sint32: GL_TYPES.INT,
	sint32x2: GL_TYPES.INT,
	sint32x3: GL_TYPES.INT,
	sint32x4: GL_TYPES.INT
};
function getGlTypeFromFormat(format) {
	return infoMap[format] ?? infoMap.float32;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/geometry/GlGeometrySystem.mjs
var topologyToGlMap = {
	"point-list": 0,
	"line-list": 1,
	"line-strip": 3,
	"triangle-list": 4,
	"triangle-strip": 5
};
var GlGeometryGpuData = class {
	constructor() {
		this.vaoCache = /* @__PURE__ */ Object.create(null);
	}
	destroy() {
		this.vaoCache = /* @__PURE__ */ Object.create(null);
	}
};
var GlGeometrySystem = class {
	/** @param renderer - The renderer this System works for. */
	constructor(renderer) {
		this._renderer = renderer;
		this._activeGeometry = null;
		this._activeVao = null;
		this.hasVao = true;
		this.hasInstance = true;
		this._managedGeometries = new GCManagedHash({
			renderer,
			type: "resource",
			onUnload: this.onGeometryUnload.bind(this),
			name: "glGeometry"
		});
	}
	/** Sets up the renderer context and necessary buffers. */
	contextChange() {
		const gl = this.gl = this._renderer.gl;
		if (!this._renderer.context.supports.vertexArrayObject) throw new Error("[PixiJS] Vertex Array Objects are not supported on this device");
		this.destroyAll(true);
		const nativeVaoExtension = this._renderer.context.extensions.vertexArrayObject;
		if (nativeVaoExtension) {
			gl.createVertexArray = () => nativeVaoExtension.createVertexArrayOES();
			gl.bindVertexArray = (vao) => nativeVaoExtension.bindVertexArrayOES(vao);
			gl.deleteVertexArray = (vao) => nativeVaoExtension.deleteVertexArrayOES(vao);
		}
		const nativeInstancedExtension = this._renderer.context.extensions.vertexAttribDivisorANGLE;
		if (nativeInstancedExtension) {
			gl.drawArraysInstanced = (a, b, c, d) => {
				nativeInstancedExtension.drawArraysInstancedANGLE(a, b, c, d);
			};
			gl.drawElementsInstanced = (a, b, c, d, e) => {
				nativeInstancedExtension.drawElementsInstancedANGLE(a, b, c, d, e);
			};
			gl.vertexAttribDivisor = (a, b) => nativeInstancedExtension.vertexAttribDivisorANGLE(a, b);
		}
		this._activeGeometry = null;
		this._activeVao = null;
	}
	/**
	* Binds geometry so that is can be drawn. Creating a Vao if required
	* @param geometry - Instance of geometry to bind.
	* @param program - Instance of program to use vao for.
	*/
	bind(geometry, program) {
		const gl = this.gl;
		this._activeGeometry = geometry;
		const vao = this.getVao(geometry, program);
		if (this._activeVao !== vao) {
			this._activeVao = vao;
			gl.bindVertexArray(vao);
		}
		this.updateBuffers();
	}
	/** Reset and unbind any active VAO and geometry. */
	resetState() {
		this.unbind();
	}
	/** Update buffers of the currently bound geometry. */
	updateBuffers() {
		const geometry = this._activeGeometry;
		const bufferSystem = this._renderer.buffer;
		for (let i = 0; i < geometry.buffers.length; i++) {
			const buffer = geometry.buffers[i];
			bufferSystem.updateBuffer(buffer);
		}
		geometry._gcLastUsed = this._renderer.gc.now;
	}
	/**
	* Check compatibility between a geometry and a program
	* @param geometry - Geometry instance.
	* @param program - Program instance.
	*/
	checkCompatibility(geometry, program) {
		const geometryAttributes = geometry.attributes;
		const shaderAttributes = program._attributeData;
		for (const j in shaderAttributes) if (!geometryAttributes[j]) throw new Error(`shader and geometry incompatible, geometry missing the "${j}" attribute`);
	}
	/**
	* Takes a geometry and program and generates a unique signature for them.
	* @param geometry - To get signature from.
	* @param program - To test geometry against.
	* @returns - Unique signature of the geometry and program
	*/
	getSignature(geometry, program) {
		const attribs = geometry.attributes;
		const shaderAttributes = program._attributeData;
		const strings = ["g", geometry.uid];
		for (const i in attribs) if (shaderAttributes[i]) strings.push(i, shaderAttributes[i].location);
		return strings.join("-");
	}
	getVao(geometry, program) {
		return geometry._gpuData[this._renderer.uid]?.vaoCache[program._key] || this.initGeometryVao(geometry, program);
	}
	/**
	* Creates or gets Vao with the same structure as the geometry and stores it on the geometry.
	* If vao is created, it is bound automatically. We use a shader to infer what and how to set up the
	* attribute locations.
	* @param geometry - Instance of geometry to to generate Vao for.
	* @param program
	* @param _incRefCount - Increment refCount of all geometry buffers.
	*/
	initGeometryVao(geometry, program, _incRefCount = true) {
		const gl = this._renderer.gl;
		const bufferSystem = this._renderer.buffer;
		this._renderer.shader._getProgramData(program);
		this.checkCompatibility(geometry, program);
		const signature = this.getSignature(geometry, program);
		let gpuData = geometry._gpuData[this._renderer.uid];
		if (!gpuData) {
			gpuData = new GlGeometryGpuData();
			geometry._gpuData[this._renderer.uid] = gpuData;
			this._managedGeometries.add(geometry);
		}
		const vaoObjectHash = gpuData.vaoCache;
		let vao = vaoObjectHash[signature];
		if (vao) {
			vaoObjectHash[program._key] = vao;
			return vao;
		}
		ensureAttributes(geometry, program._attributeData);
		const buffers = geometry.buffers;
		vao = gl.createVertexArray();
		gl.bindVertexArray(vao);
		for (let i = 0; i < buffers.length; i++) {
			const buffer = buffers[i];
			bufferSystem.bind(buffer);
		}
		this.activateVao(geometry, program);
		vaoObjectHash[program._key] = vao;
		vaoObjectHash[signature] = vao;
		gl.bindVertexArray(null);
		return vao;
	}
	onGeometryUnload(geometry, contextLost = false) {
		const gpuData = geometry._gpuData[this._renderer.uid];
		if (!gpuData) return;
		const vaoCache = gpuData.vaoCache;
		if (!contextLost) for (const i in vaoCache) {
			if (this._activeVao === vaoCache[i]) this.resetState();
			this.gl.deleteVertexArray(vaoCache[i]);
		}
	}
	/**
	* Dispose all WebGL resources of all managed geometries.
	* @param [contextLost=false] - If context was lost, we suppress `gl.delete` calls
	*/
	destroyAll(contextLost = false) {
		this._managedGeometries.removeAll(contextLost);
	}
	/**
	* Activate vertex array object.
	* @param geometry - Geometry instance.
	* @param program - Shader program instance.
	*/
	activateVao(geometry, program) {
		const gl = this._renderer.gl;
		const bufferSystem = this._renderer.buffer;
		const attributes = geometry.attributes;
		if (geometry.indexBuffer) bufferSystem.bind(geometry.indexBuffer);
		let lastBuffer = null;
		for (const j in attributes) {
			const attribute = attributes[j];
			const buffer = attribute.buffer;
			const glBuffer = bufferSystem.getGlBuffer(buffer);
			const programAttrib = program._attributeData[j];
			if (programAttrib) {
				if (lastBuffer !== glBuffer) {
					bufferSystem.bind(buffer);
					lastBuffer = glBuffer;
				}
				const location = programAttrib.location;
				gl.enableVertexAttribArray(location);
				const attributeInfo = getAttributeInfoFromFormat(attribute.format);
				const type = getGlTypeFromFormat(attribute.format);
				if (programAttrib.format?.substring(1, 4) === "int") gl.vertexAttribIPointer(location, attributeInfo.size, type, attribute.stride, attribute.offset);
				else gl.vertexAttribPointer(location, attributeInfo.size, type, attributeInfo.normalised, attribute.stride, attribute.offset);
				if (attribute.instance) {
					if (this.hasInstance) {
						const divisor = attribute.divisor ?? 1;
						gl.vertexAttribDivisor(location, divisor);
					} else throw new Error("geometry error, GPU Instancing is not supported on this device");
				}
			}
		}
	}
	/**
	* Draws the currently bound geometry.
	* @param topology - The type primitive to render.
	* @param size - The number of elements to be rendered. If not specified, an indexed geometry
	*  falls back to {@link Geometry.indexCount} and then to its whole index buffer, and a
	*  non-indexed one to {@link Geometry.vertexCount}.
	* @param start - The starting vertex in the geometry to start drawing from. If not specified,
	*  drawing will start from the first vertex.
	* @param instanceCount - The number of instances of the set of elements to execute. If not specified,
	*  all instances will be drawn.
	* @returns This instance of the geometry system.
	*/
	draw(topology, size, start, instanceCount) {
		const { gl } = this._renderer;
		const geometry = this._activeGeometry;
		const glTopology = topologyToGlMap[topology || geometry.topology];
		instanceCount ?? (instanceCount = geometry.instanceCount);
		if (geometry.indexBuffer) {
			const byteSize = geometry.indexBuffer.data.BYTES_PER_ELEMENT;
			const glType = byteSize === 2 ? gl.UNSIGNED_SHORT : gl.UNSIGNED_INT;
			const count = size || geometry.indexCount || geometry.indexBuffer.data.length;
			const byteOffset = (start || 0) * byteSize;
			if (instanceCount !== 1) gl.drawElementsInstanced(glTopology, count, glType, byteOffset, instanceCount);
			else gl.drawElements(glTopology, count, glType, byteOffset);
		} else if (instanceCount !== 1) gl.drawArraysInstanced(glTopology, start || 0, size || geometry.vertexCount, instanceCount);
		else gl.drawArrays(glTopology, start || 0, size || geometry.vertexCount);
		return this;
	}
	/** Unbind/reset everything. */
	unbind() {
		this.gl.bindVertexArray(null);
		this._activeVao = null;
		this._activeGeometry = null;
	}
	destroy() {
		this._managedGeometries.destroy();
		this._renderer = null;
		this.gl = null;
		this._activeVao = null;
		this._activeGeometry = null;
	}
};
/** @ignore */
GlGeometrySystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "geometry"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/GlBackBufferSystem.mjs
var bigTriangleGeometry = new Geometry({ attributes: { aPosition: [
	-1,
	-1,
	3,
	-1,
	-1,
	3
] } });
var _GlBackBufferSystem = class _GlBackBufferSystem {
	constructor(renderer) {
		/** if true, the back buffer is used */
		this.useBackBuffer = false;
		this._useBackBufferThisRender = false;
		this._renderer = renderer;
	}
	init(options = {}) {
		const { useBackBuffer, antialias } = {
			..._GlBackBufferSystem.defaultOptions,
			...options
		};
		this.useBackBuffer = useBackBuffer;
		this._antialias = antialias;
		if (!this._renderer.context.supports.msaa) {
			warn("antialiasing, is not supported on when using the back buffer");
			this._antialias = false;
		}
		this._state = State.for2d();
		const bigTriangleProgram = new GlProgram({
			vertex: `
                attribute vec2 aPosition;
                out vec2 vUv;

                void main() {
                    gl_Position = vec4(aPosition, 0.0, 1.0);

                    vUv = (aPosition + 1.0) / 2.0;

                    // flip dem UVs
                    vUv.y = 1.0 - vUv.y;
                }`,
			fragment: `
                in vec2 vUv;
                out vec4 finalColor;

                uniform sampler2D uTexture;

                void main() {
                    finalColor = texture(uTexture, vUv);
                }`,
			name: "big-triangle"
		});
		this._bigTriangleShader = new Shader({
			glProgram: bigTriangleProgram,
			resources: { uTexture: Texture.WHITE.source }
		});
	}
	/**
	* This is called before the RenderTargetSystem is started. This is where
	* we replace the target with the back buffer if required.
	* @param options - The options for this render.
	*/
	renderStart(options) {
		const renderTarget = this._renderer.renderTarget.getRenderTarget(options.target);
		this._useBackBufferThisRender = this.useBackBuffer && !!renderTarget.isRoot;
		if (this._useBackBufferThisRender) {
			const renderTarget2 = this._renderer.renderTarget.getRenderTarget(options.target);
			this._targetTexture = renderTarget2.colorTexture;
			options.target = this._getBackBufferTexture(renderTarget2.colorTexture);
		}
	}
	renderEnd() {
		this._presentBackBuffer();
	}
	_presentBackBuffer() {
		const renderer = this._renderer;
		renderer.renderTarget.finishRenderPass();
		if (!this._useBackBufferThisRender) return;
		renderer.renderTarget.bind({
			target: this._targetTexture,
			clear: false
		});
		this._bigTriangleShader.resources.uTexture = this._backBufferTexture.source;
		renderer.encoder.draw({
			geometry: bigTriangleGeometry,
			shader: this._bigTriangleShader,
			state: this._state
		});
	}
	_getBackBufferTexture(targetSourceTexture) {
		this._backBufferTexture = this._backBufferTexture || new Texture({ source: new TextureSource({
			width: targetSourceTexture.width,
			height: targetSourceTexture.height,
			resolution: targetSourceTexture._resolution,
			antialias: this._antialias
		}) });
		this._backBufferTexture.source.resize(targetSourceTexture.width, targetSourceTexture.height, targetSourceTexture._resolution);
		return this._backBufferTexture;
	}
	/** destroys the back buffer */
	destroy() {
		if (this._backBufferTexture) {
			this._backBufferTexture.destroy();
			this._backBufferTexture = null;
		}
	}
};
/** @ignore */
_GlBackBufferSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "backBuffer",
	priority: 1
};
/** default options for the back buffer system */
_GlBackBufferSystem.defaultOptions = { 
/** if true will use the back buffer where required */
useBackBuffer: false };
var GlBackBufferSystem = _GlBackBufferSystem;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/GlColorMaskSystem.mjs
var GlColorMaskSystem = class {
	constructor(renderer) {
		this._colorMaskCache = 15;
		this._renderer = renderer;
	}
	setMask(colorMask) {
		if (this._colorMaskCache === colorMask) return;
		this._colorMaskCache = colorMask;
		this._renderer.gl.colorMask(!!(colorMask & 8), !!(colorMask & 4), !!(colorMask & 2), !!(colorMask & 1));
	}
};
/** @ignore */
GlColorMaskSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "colorMask"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/GlEncoderSystem.mjs
var GlEncoderSystem = class {
	constructor(renderer) {
		this.commandFinished = Promise.resolve();
		this._renderer = renderer;
	}
	setGeometry(geometry, shader) {
		this._renderer.geometry.bind(geometry, shader.glProgram);
	}
	finishRenderPass() {}
	draw(options) {
		const renderer = this._renderer;
		const { geometry, shader, state, skipSync, topology: type, size, start, instanceCount } = options;
		renderer.shader.bind(shader, skipSync);
		renderer.geometry.bind(geometry, renderer.shader._activeProgram);
		if (state) renderer.state.set(state);
		renderer.geometry.draw(type, size, start, instanceCount ?? geometry.instanceCount);
	}
	destroy() {
		this._renderer = null;
	}
};
/** @ignore */
GlEncoderSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "encoder"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/GlLimitsSystem.mjs
var GlLimitsSystem = class {
	constructor(renderer) {
		this._renderer = renderer;
	}
	contextChange() {
		const gl = this._renderer.gl;
		this.maxTextures = gl.getParameter(gl.MAX_TEXTURE_IMAGE_UNITS);
		this.maxBatchableTextures = checkMaxIfStatementsInShader(this.maxTextures, gl);
		const isWebGl2 = this._renderer.context.webGLVersion === 2;
		this.maxUniformBindings = isWebGl2 ? gl.getParameter(gl.MAX_UNIFORM_BUFFER_BINDINGS) : 0;
		this.minUniformBufferOffsetAlignment = isWebGl2 ? gl.getParameter(gl.UNIFORM_BUFFER_OFFSET_ALIGNMENT) : 0;
	}
	destroy() {}
};
/** @ignore */
GlLimitsSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "limits"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/GlRenderTarget.mjs
var GlRenderTarget = class {
	constructor() {
		this.width = -1;
		this.height = -1;
		this.msaa = false;
		/**
		* Tracks which mip level is currently attached to this render target's framebuffer.
		* This lets us skip redundant framebufferTexture2D calls on the common path.
		* @internal
		*/
		this._attachedMipLevel = 0;
		/**
		* Tracks which array layer (or cube face index) is currently attached to this render target's framebuffer.
		* For non-array 2D textures this will always be 0.
		* @internal
		*/
		this._attachedLayer = 0;
		/**
		* Which color attachments the framebuffer's draw buffers currently enable, one bit per
		* attachment. Only tracked for targets with several attachments; `-1` means unknown.
		* @internal
		*/
		this._drawBuffersMask = -1;
		/**
		* Tracks which renderbuffer is currently attached as this MSAA target's depth/stencil, when it has a
		* depth/stencil texture. WebGL textures can't be multisampled, so the texture keeps its samples in its
		* `GlTexture.msaaRenderBuffer` and the target attaches that; it is only re-attached when the texture makes
		* a new one. It belongs to the texture, so the target never deletes it.
		* @internal
		*/
		this._attachedDepthStencilRenderBuffer = null;
		/**
		* The stencil state the stencil system and the mask pipe track for this target on this renderer.
		* It lives here rather than in a uid-keyed record so it is restored when the target is bound again
		* and freed with the backend object when the target dies.
		*/
		this.stencilMode = STENCIL_MODES.DISABLED;
		/** the stencil reference value that goes with `stencilMode` */
		this.stencilReference = 0;
		/** how many stencil masks are currently pushed on this target */
		this.maskStackIndex = 0;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/GlStencilSystem.mjs
var GlStencilSystem = class {
	constructor(renderer) {
		this._stencilCache = {
			enabled: false,
			stencilReference: 0,
			stencilMode: STENCIL_MODES.NONE
		};
		this._renderer = renderer;
		renderer.renderTarget.onRenderTargetChange.add(this);
	}
	contextChange(gl) {
		this._gl = gl;
		this._comparisonFuncMapping = {
			always: gl.ALWAYS,
			never: gl.NEVER,
			equal: gl.EQUAL,
			"not-equal": gl.NOTEQUAL,
			less: gl.LESS,
			"less-equal": gl.LEQUAL,
			greater: gl.GREATER,
			"greater-equal": gl.GEQUAL
		};
		this._stencilOpsMapping = {
			keep: gl.KEEP,
			zero: gl.ZERO,
			replace: gl.REPLACE,
			invert: gl.INVERT,
			"increment-clamp": gl.INCR,
			"decrement-clamp": gl.DECR,
			"increment-wrap": gl.INCR_WRAP,
			"decrement-wrap": gl.DECR_WRAP
		};
		this._activeGpuRenderTarget = null;
		this.resetState();
	}
	onRenderTargetChange(renderTarget) {
		if (this._activeRenderTarget === renderTarget) return;
		this._activeRenderTarget = renderTarget;
		const gpuRenderTarget = this._renderer.renderTarget.getGpuRenderTarget(renderTarget);
		this._activeGpuRenderTarget = gpuRenderTarget;
		this.setStencilMode(gpuRenderTarget.stencilMode, gpuRenderTarget.stencilReference);
	}
	resetState() {
		this._stencilCache.enabled = false;
		this._stencilCache.stencilMode = STENCIL_MODES.NONE;
		this._stencilCache.stencilReference = 0;
	}
	setStencilMode(stencilMode, stencilReference) {
		const gpuRenderTarget = this._activeGpuRenderTarget ?? (this._activeGpuRenderTarget = this._renderer.renderTarget.getGpuRenderTarget(this._activeRenderTarget));
		const gl = this._gl;
		const mode = GpuStencilModesToPixi[stencilMode];
		const _stencilCache = this._stencilCache;
		gpuRenderTarget.stencilMode = stencilMode;
		gpuRenderTarget.stencilReference = stencilReference;
		if (stencilMode === STENCIL_MODES.DISABLED) {
			if (this._stencilCache.enabled) {
				this._stencilCache.enabled = false;
				gl.disable(gl.STENCIL_TEST);
			}
			return;
		}
		if (!this._stencilCache.enabled) {
			this._stencilCache.enabled = true;
			gl.enable(gl.STENCIL_TEST);
		}
		if (stencilMode !== _stencilCache.stencilMode || _stencilCache.stencilReference !== stencilReference) {
			_stencilCache.stencilMode = stencilMode;
			_stencilCache.stencilReference = stencilReference;
			gl.stencilFunc(this._comparisonFuncMapping[mode.stencilBack.compare], stencilReference, 255);
			gl.stencilOp(gl.KEEP, gl.KEEP, this._stencilOpsMapping[mode.stencilBack.passOp]);
		}
	}
	destroy() {
		this._renderer.renderTarget.onRenderTargetChange.remove(this);
		this._renderer = null;
		this._gl = null;
		this._activeRenderTarget = null;
		this._activeGpuRenderTarget = null;
	}
};
/** @ignore */
GlStencilSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "stencil"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/utils/createUboElementsSTD40.mjs
var WGSL_TO_STD40_SIZE = {
	f32: 4,
	i32: 4,
	"vec2<f32>": 8,
	"vec3<f32>": 12,
	"vec4<f32>": 16,
	"vec2<i32>": 8,
	"vec3<i32>": 12,
	"vec4<i32>": 16,
	u32: 4,
	"vec2<u32>": 8,
	"vec3<u32>": 12,
	"vec4<u32>": 16,
	"mat2x2<f32>": 32,
	"mat3x3<f32>": 48,
	"mat4x4<f32>": 64
};
function createUboElementsSTD40(uniformData) {
	const uboElements = uniformData.map((data) => ({
		data,
		offset: 0,
		size: 0
	}));
	const chunkSize = 16;
	let size = 0;
	let offset = 0;
	for (let i = 0; i < uboElements.length; i++) {
		const uboElement = uboElements[i];
		size = WGSL_TO_STD40_SIZE[uboElement.data.type];
		if (!size) throw new Error(`Unknown type ${uboElement.data.type}`);
		if (uboElement.data.size > 1) size = Math.max(size, chunkSize) * uboElement.data.size;
		const boundary = size === 12 ? 16 : size;
		uboElement.size = size;
		const curOffset = offset % chunkSize;
		if (curOffset > 0 && chunkSize - curOffset < boundary) offset += (chunkSize - curOffset) % 16;
		else offset += (size - curOffset % size) % size;
		uboElement.offset = offset;
		offset += size;
	}
	offset = Math.ceil(offset / 16) * 16;
	return {
		uboElements,
		size: offset
	};
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/utils/generateArraySyncSTD40.mjs
function generateArraySyncSTD40(uboElement, offsetToAdd) {
	const rowSize = Math.max(WGSL_TO_STD40_SIZE[uboElement.data.type] / 16, 1);
	const elementSize = uboElement.data.value.length / uboElement.data.size;
	const remainder = (4 - elementSize % 4) % 4;
	const data = uboElement.data.type.indexOf("i32") >= 0 ? "dataInt32" : "data";
	return `
        v = uv.${uboElement.data.name};
        offset += ${offsetToAdd};

        arrayOffset = offset;

        t = 0;

        for(var i=0; i < ${uboElement.data.size * rowSize}; i++)
        {
            for(var j = 0; j < ${elementSize}; j++)
            {
                ${data}[arrayOffset++] = v[t++];
            }
            ${remainder !== 0 ? `arrayOffset += ${remainder};` : ""}
        }
    `;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/utils/createUboSyncSTD40.mjs
function createUboSyncFunctionSTD40(uboElements) {
	return compileBufferSync(uboElements, uboSyncFunctionsSTD40, generateArraySyncSTD40);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/GlUboSystem.mjs
var GlUboSystem = class extends UboSystem {
	constructor() {
		super({
			createUboElements: createUboElementsSTD40,
			generateUboSync: createUboSyncFunctionSTD40
		});
	}
};
/** @ignore */
GlUboSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "ubo"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/renderTarget/GlRenderTargetAdaptor.mjs
var GlRenderTargetAdaptor = class {
	constructor() {
		this._clearColorCache = [
			0,
			0,
			0,
			0
		];
		this._viewPortCache = new Rectangle();
		/**
		* The framebuffer currently bound to `gl.FRAMEBUFFER`, used to skip a redundant `bindFramebuffer`
		* when re-binding the same target. `undefined` means "unknown" (force a real bind). All framebuffer
		* binding must go through {@link bindFramebuffer} to keep this coherent; {@link resetState} marks
		* it unknown when external GL code may have changed the binding.
		*/
		this._boundFramebuffer = void 0;
		/**
		* Whether the canvas's own framebuffer is multisampled: the browser antialiases it when the context
		* was created with `antialias`, which a root target's `msaa` flag (Pixi's own MSAA) doesn't cover.
		*/
		this._canvasMultisampled = false;
		/** scratch clear values for integer attachments (see _clearEachAttachment) */
		this._clearUint = /* @__PURE__ */ new Uint32Array(4);
		this._clearInt = /* @__PURE__ */ new Int32Array(4);
	}
	init(renderer, renderTargetSystem) {
		this._renderer = renderer;
		this._renderTargetSystem = renderTargetSystem;
		renderer.runners.contextChange.add(this);
	}
	contextChange() {
		this._clearColorCache = [
			0,
			0,
			0,
			0
		];
		this._viewPortCache = new Rectangle();
		this._boundFramebuffer = void 0;
		const gl = this._renderer.gl;
		this._canvasMultisampled = !!gl.getContextAttributes()?.antialias;
		this._drawBuffersCache = [];
	}
	copyToTexture(sourceRenderSurfaceTexture, destinationTexture, originSrc, size, originDest) {
		const renderTargetSystem = this._renderTargetSystem;
		const renderer = this._renderer;
		const glRenderTarget = renderTargetSystem.getGpuRenderTarget(sourceRenderSurfaceTexture);
		const gl = renderer.gl;
		this.finishRenderPass(sourceRenderSurfaceTexture);
		gl.bindFramebuffer(gl.FRAMEBUFFER, glRenderTarget.resolveTargetFramebuffer);
		this._boundFramebuffer = glRenderTarget.resolveTargetFramebuffer;
		renderer.texture.bind(destinationTexture, 0);
		gl.copyTexSubImage2D(gl.TEXTURE_2D, 0, originDest.x, originDest.y, originSrc.x, originSrc.y, size.width, size.height);
		return destinationTexture;
	}
	copyDepthTexture(source, destination, originSrc, size, originDest) {
		const renderTargetSystem = this._renderTargetSystem;
		const gl = this._renderer.gl;
		this.finishRenderPass(source);
		const destinationRenderTarget = renderTargetSystem.getRenderTarget(destination);
		const srcGl = renderTargetSystem.getGpuRenderTarget(source);
		const dstGl = renderTargetSystem.getGpuRenderTarget(destinationRenderTarget);
		let readFramebuffer = srcGl.framebuffer;
		if ((srcGl.msaa || source.isRoot && this._canvasMultisampled) && (originSrc.x !== originDest.x || originSrc.y !== originDest.y)) {
			srcGl.resolveTargetFramebuffer ?? (srcGl.resolveTargetFramebuffer = gl.createFramebuffer());
			gl.bindFramebuffer(gl.FRAMEBUFFER, srcGl.resolveTargetFramebuffer);
			this._attachDepthStencilTexture(source, 0, 0);
			gl.bindFramebuffer(gl.READ_FRAMEBUFFER, srcGl.framebuffer);
			gl.blitFramebuffer(originSrc.x, originSrc.y, originSrc.x + size.width, originSrc.y + size.height, originSrc.x, originSrc.y, originSrc.x + size.width, originSrc.y + size.height, gl.DEPTH_BUFFER_BIT, gl.NEAREST);
			readFramebuffer = srcGl.resolveTargetFramebuffer;
		}
		gl.bindFramebuffer(gl.READ_FRAMEBUFFER, readFramebuffer);
		gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, dstGl.framebuffer);
		this._boundFramebuffer = void 0;
		gl.blitFramebuffer(originSrc.x, originSrc.y, originSrc.x + size.width, originSrc.y + size.height, originDest.x, originDest.y, originDest.x + size.width, originDest.y + size.height, gl.DEPTH_BUFFER_BIT, gl.NEAREST);
	}
	startRenderPass(renderTarget, clear = true, clearColor, viewport, mipLevel = 0, layer = 0) {
		const gpuRenderTarget = this._renderTargetSystem.getGpuRenderTarget(renderTarget);
		if (layer !== 0 && this._renderer.context.webGLVersion < 2) throw new Error("[RenderTargetSystem] Rendering to array layers requires WebGL2.");
		if (mipLevel > 0) {
			if (gpuRenderTarget.msaa) throw new Error("[RenderTargetSystem] Rendering to mip levels is not supported with MSAA render targets.");
			if (this._renderer.context.webGLVersion < 2) throw new Error("[RenderTargetSystem] Rendering to mip levels requires WebGL2.");
		}
		renderTarget.colorAttachments.forEach((attachment) => {
			this._renderer.texture.unbind(attachment.texture);
		});
		const gl = this._renderer.gl;
		this.bindFramebuffer(gpuRenderTarget.framebuffer);
		if (!renderTarget.isRoot && renderTarget.colorAttachments.length > 0 && (gpuRenderTarget._attachedMipLevel !== mipLevel || gpuRenderTarget._attachedLayer !== layer)) {
			renderTarget.colorAttachments.forEach((attachment, i) => {
				const colorTexture = attachment.texture;
				const glSource = this._renderer.texture.getGlSource(colorTexture);
				if (glSource.target === gl.TEXTURE_2D) {
					if (layer !== 0) throw new Error("[RenderTargetSystem] layer must be 0 when rendering to 2D textures in WebGL.");
					gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, glSource.texture, mipLevel);
				} else if (glSource.target === gl.TEXTURE_2D_ARRAY || glSource.target === gl.TEXTURE_3D) gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, glSource.texture, mipLevel, layer);
				else if (glSource.target === gl.TEXTURE_CUBE_MAP) {
					if (layer < 0 || layer > 5) throw new Error("[RenderTargetSystem] Cube map layer must be between 0 and 5.");
					gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_CUBE_MAP_POSITIVE_X + layer, glSource.texture, mipLevel);
				} else throw new Error("[RenderTargetSystem] Unsupported texture target for render-to-layer in WebGL.");
			});
			gpuRenderTarget._attachedMipLevel = mipLevel;
			gpuRenderTarget._attachedLayer = layer;
		}
		if (gpuRenderTarget.framebuffer) {
			if (renderTarget.depthStencilAttachment) {
				if (gpuRenderTarget.msaa) this._attachMsaaDepthStencil(renderTarget, gpuRenderTarget);
				else this._attachDepthStencilTexture(renderTarget, mipLevel, layer);
			} else if (!gpuRenderTarget.depthStencilRenderBuffer && (renderTarget.stencil || renderTarget.depth)) this._initStencil(gpuRenderTarget);
		}
		const colorCount = renderTarget.colorAttachments.length;
		if (colorCount > 1 && gpuRenderTarget._drawBuffersMask === -1) this._setDrawBuffers(renderTarget, (1 << colorCount) - 1);
		let viewPortY = viewport.y;
		if (renderTarget.isRoot) viewPortY = renderTarget.pixelHeight - viewport.height - viewport.y;
		const viewPortCache = this._viewPortCache;
		if (viewPortCache.x !== viewport.x || viewPortCache.y !== viewPortY || viewPortCache.width !== viewport.width || viewPortCache.height !== viewport.height) {
			viewPortCache.x = viewport.x;
			viewPortCache.y = viewPortY;
			viewPortCache.width = viewport.width;
			viewPortCache.height = viewport.height;
			gl.viewport(viewport.x, viewPortY, viewport.width, viewport.height);
		}
		this.clear(renderTarget, clear, clearColor);
		const activeProgram = this._renderer.shader._activeProgram;
		if (colorCount > 1 && activeProgram) this.setFragmentOutputs(activeProgram);
	}
	/**
	* On a target with several color attachments, switches on only the attachments the program has a
	* fragment output for. GLES leaves an attachment undefined when it's switched on but the shader
	* doesn't write it, so a color-only draw would otherwise overwrite every other attachment.
	* WebGL1 keeps every attachment on, as it always has.
	*
	* Takes the program rather than its outputs so they're only read (and parsed, on first use)
	* for a target that has several attachments.
	* @param program - the bound program; outputs it couldn't read switch every attachment on
	* @internal
	*/
	setFragmentOutputs(program) {
		const renderTarget = this._renderTargetSystem.renderTarget;
		const count = renderTarget?.colorAttachments.length ?? 0;
		if (count < 2 || this._renderer.context.webGLVersion === 1) return;
		const all = (1 << count) - 1;
		this._setDrawBuffers(renderTarget, (program.fragmentOutputMask ?? all) & all);
	}
	/**
	* Sets which color attachments are switched on: exactly those in `mask` (one bit each: 0b101 = 0 and 2),
	* and records the setting on the target, so a call that changes nothing makes no GL call.
	*
	* Draw buffers belong to a framebuffer and can only be set while it's bound, so a target that
	* isn't bound is left alone; its next pass sets it. Single-attachment targets are never touched.
	* @param renderTarget - the target whose attachments to switch
	* @param mask - the attachments to switch on
	*/
	_setDrawBuffers(renderTarget, mask) {
		if (renderTarget.colorAttachments.length < 2) return;
		const glRenderTarget = this._renderTargetSystem.getGpuRenderTarget(renderTarget);
		if (glRenderTarget.framebuffer !== this._boundFramebuffer) return;
		if (glRenderTarget._drawBuffersMask === mask) return;
		glRenderTarget._drawBuffersMask = mask;
		const buffers = this._getDrawBuffers(mask);
		if (this._renderer.context.webGLVersion === 1) {
			const ext = this._renderer.context.extensions.drawBuffers;
			if (!ext) warn("[RenderTexture] This WebGL1 context does not support rendering to multiple targets");
			else ext.drawBuffersWEBGL(buffers);
		} else this._renderer.gl.drawBuffers(buffers);
	}
	/**
	* The `gl.drawBuffers` list for a mask. It runs only up to the last attachment that's on: GL
	* switches off every draw buffer past the end of the list, so the same list serves a target with
	* any number of attachments. A mask of 0 (a shader with no color output) is `[NONE]`.
	* @param mask - the attachments to enable, one bit each
	* @returns the cached list
	*/
	_getDrawBuffers(mask) {
		let buffers = this._drawBuffersCache[mask];
		if (!buffers) {
			const gl = this._renderer.gl;
			buffers = this._drawBuffersCache[mask] = [];
			for (let i = 0; mask >> i > 0; i++) buffers[i] = mask & 1 << i ? gl.COLOR_ATTACHMENT0 + i : gl.NONE;
			if (buffers.length === 0) buffers[0] = gl.NONE;
		}
		return buffers;
	}
	finishRenderPass(renderTarget) {
		const glRenderTarget = this._renderTargetSystem.getGpuRenderTarget(renderTarget);
		if (!glRenderTarget.msaa || renderTarget.colorAttachments.length === 0) return;
		const gl = this._renderer.gl;
		gl.bindFramebuffer(gl.FRAMEBUFFER, glRenderTarget.resolveTargetFramebuffer);
		gl.bindFramebuffer(gl.READ_FRAMEBUFFER, glRenderTarget.framebuffer);
		const count = renderTarget.colorAttachments.length;
		if (count === 1) gl.blitFramebuffer(0, 0, glRenderTarget.width, glRenderTarget.height, 0, 0, glRenderTarget.width, glRenderTarget.height, gl.COLOR_BUFFER_BIT, gl.NEAREST);
		else {
			for (let i = 0; i < count; i++) {
				gl.readBuffer(gl.COLOR_ATTACHMENT0 + i);
				gl.drawBuffers(this._getDrawBuffers(1 << i));
				gl.blitFramebuffer(0, 0, glRenderTarget.width, glRenderTarget.height, 0, 0, glRenderTarget.width, glRenderTarget.height, gl.COLOR_BUFFER_BIT, gl.NEAREST);
			}
			gl.readBuffer(gl.COLOR_ATTACHMENT0);
			gl.drawBuffers(this._getDrawBuffers(1));
		}
		gl.bindFramebuffer(gl.FRAMEBUFFER, glRenderTarget.framebuffer);
		this._boundFramebuffer = glRenderTarget.framebuffer;
	}
	initGpuRenderTarget(renderTarget) {
		const gl = this._renderer.gl;
		const glRenderTarget = new GlRenderTarget();
		glRenderTarget._attachedMipLevel = 0;
		glRenderTarget._attachedLayer = 0;
		const colorTexture = renderTarget.colorTexture;
		if (colorTexture instanceof CanvasSource) {
			this._renderer.context.ensureCanvasSize(colorTexture.resource);
			glRenderTarget.framebuffer = null;
			return glRenderTarget;
		}
		glRenderTarget.width = renderTarget.pixelWidth;
		glRenderTarget.height = renderTarget.pixelHeight;
		if (renderTarget.colorAttachments.length === 0) this._initDepth(renderTarget, glRenderTarget);
		else this._initColor(renderTarget, glRenderTarget);
		if (renderTarget.depthStencilAttachment && !glRenderTarget.msaa) this._attachDepthStencilTexture(renderTarget, 0, 0);
		gl.bindFramebuffer(gl.FRAMEBUFFER, null);
		this._boundFramebuffer = null;
		return glRenderTarget;
	}
	destroyGpuRenderTarget(gpuRenderTarget) {
		const gl = this._renderer.gl;
		if (gpuRenderTarget.framebuffer) {
			gl.deleteFramebuffer(gpuRenderTarget.framebuffer);
			gpuRenderTarget.framebuffer = null;
		}
		if (gpuRenderTarget.resolveTargetFramebuffer) {
			gl.deleteFramebuffer(gpuRenderTarget.resolveTargetFramebuffer);
			gpuRenderTarget.resolveTargetFramebuffer = null;
		}
		if (gpuRenderTarget.depthStencilRenderBuffer) {
			gl.deleteRenderbuffer(gpuRenderTarget.depthStencilRenderBuffer);
			gpuRenderTarget.depthStencilRenderBuffer = null;
		}
	}
	/**
	* Clears the target, when a pass opens and on an explicit `clear()`. `clear` decides whether color
	* clears, and a color attachment whose own `loadOp` is `'load'` keeps its contents anyway. WebGL1
	* clears all or none.
	* @param renderTarget - the target to clear
	* @param clear - what to clear
	* @param clearColor - the colour for attachments without a `clearValue`
	* @param _viewport - unused on WebGL
	* @param _mipLevel - unused on WebGL
	* @param layer - must be 0 on WebGL
	*/
	clear(renderTarget, clear, clearColor, _viewport, _mipLevel = 0, layer = 0) {
		if (layer !== 0) throw new Error("[RenderTargetSystem] Clearing array layers is not supported in WebGL renderer.");
		if (typeof clear === "boolean") clear = clear ? CLEAR.ALL : CLEAR.NONE;
		const attachments = renderTarget.colorAttachments;
		let colorMask = 0;
		if (clear & CLEAR.COLOR) {
			for (let i = 0; i < attachments.length; i++) if (attachments[i].loadOp !== "load") colorMask |= 1 << i;
		}
		if (!colorMask) clear &= ~CLEAR.COLOR;
		if (!clear) return;
		const gl = this._renderer.gl;
		const forceDepthMask = !!(clear & CLEAR.DEPTH) && !this._renderer.state.depthMaskEnabled;
		if (forceDepthMask) gl.depthMask(true);
		if (clear & CLEAR.COLOR) {
			const glRenderTarget = this._renderTargetSystem.getGpuRenderTarget(renderTarget);
			if (this._renderer.context.webGLVersion === 2 && (attachments.length > 1 || isIntegerFormat(attachments[0].texture.format)) && glRenderTarget.framebuffer === this._boundFramebuffer) {
				const previousMask = glRenderTarget._drawBuffersMask;
				this._setDrawBuffers(renderTarget, (1 << attachments.length) - 1);
				this._clearEachAttachment(renderTarget, colorMask, clearColor);
				if (previousMask !== -1) this._setDrawBuffers(renderTarget, previousMask);
				clear &= ~CLEAR.COLOR;
			} else {
				const color = attachments[0].clearValue ?? clearColor ?? this._renderTargetSystem.defaultClearColor;
				const cache = this._clearColorCache;
				if (cache[0] !== color[0] || cache[1] !== color[1] || cache[2] !== color[2] || cache[3] !== color[3]) {
					cache[0] = color[0];
					cache[1] = color[1];
					cache[2] = color[2];
					cache[3] = color[3];
					gl.clearColor(color[0], color[1], color[2], color[3]);
				}
			}
		}
		if (clear) gl.clear(clear);
		if (forceDepthMask) gl.depthMask(false);
	}
	/**
	* Clears the color attachments in `mask` (one bit each), each to its own `clearValue` or to
	* `clearColor` where it has none, with the `clearBuffer` call that matches its format. Integer
	* attachments take the numbers as integers, as WebGPU converts them.
	* @param renderTarget - the target to clear; its attachments are all switched on
	* @param mask - the attachments to clear
	* @param clearColor - the colour for attachments without a `clearValue`
	*/
	_clearEachAttachment(renderTarget, mask, clearColor) {
		const gl = this._renderer.gl;
		const attachments = renderTarget.colorAttachments;
		const fallback = clearColor ?? this._renderTargetSystem.defaultClearColor;
		for (let i = 0; i < attachments.length; i++) {
			if (!(mask & 1 << i)) continue;
			const format = attachments[i].texture.format;
			const color = attachments[i].clearValue ?? fallback;
			if (format.endsWith("uint")) {
				this._clearUint.set(color);
				gl.clearBufferuiv(gl.COLOR, i, this._clearUint);
			} else if (format.endsWith("sint")) {
				this._clearInt.set(color);
				gl.clearBufferiv(gl.COLOR, i, this._clearInt);
			} else gl.clearBufferfv(gl.COLOR, i, color);
		}
	}
	resizeGpuRenderTarget(renderTarget) {
		if (renderTarget.isRoot) return;
		const glRenderTarget = this._renderTargetSystem.getGpuRenderTarget(renderTarget);
		glRenderTarget.width = renderTarget.pixelWidth;
		glRenderTarget.height = renderTarget.pixelHeight;
		if (renderTarget.colorAttachments.length > 0) this._resizeColor(renderTarget, glRenderTarget);
		if (glRenderTarget.depthStencilRenderBuffer) this._resizeStencil(glRenderTarget);
		this._boundFramebuffer = void 0;
	}
	_initColor(renderTarget, glRenderTarget) {
		const renderer = this._renderer;
		const gl = renderer.gl;
		const resolveTargetFramebuffer = gl.createFramebuffer();
		glRenderTarget.resolveTargetFramebuffer = resolveTargetFramebuffer;
		gl.bindFramebuffer(gl.FRAMEBUFFER, resolveTargetFramebuffer);
		renderTarget.colorAttachments.forEach((colorAttachment, i) => {
			const source = colorAttachment.texture;
			if (source.antialias) {
				if (renderer.context.supports.msaa) glRenderTarget.msaa = true;
				else warn("[RenderTexture] Antialiasing on textures is not supported in WebGL1");
			}
			renderer.texture.bindSource(source, 0);
			const glSource = renderer.texture.getGlSource(source);
			const glTexture = glSource.texture;
			if (glSource.target === gl.TEXTURE_2D) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, glTexture, 0);
			else if (glSource.target === gl.TEXTURE_2D_ARRAY || glSource.target === gl.TEXTURE_3D) gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, glTexture, 0, 0);
			else if (glSource.target === gl.TEXTURE_CUBE_MAP) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_CUBE_MAP_POSITIVE_X, glTexture, 0);
			else throw new Error("[RenderTargetSystem] Unsupported texture target for framebuffer attachment.");
		});
		if (glRenderTarget.msaa) glRenderTarget.framebuffer = gl.createFramebuffer();
		else glRenderTarget.framebuffer = resolveTargetFramebuffer;
		this._resizeColor(renderTarget, glRenderTarget);
	}
	_initDepth(_renderTarget, glRenderTarget) {
		const renderer = this._renderer;
		if (renderer.context.webGLVersion < 2) throw new Error("[RenderTargetSystem] Depth-only render targets require WebGL2.");
		const gl = renderer.gl;
		const framebuffer = gl.createFramebuffer();
		glRenderTarget.resolveTargetFramebuffer = framebuffer;
		glRenderTarget.framebuffer = framebuffer;
		gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
		gl.drawBuffers([gl.NONE]);
		gl.readBuffer(gl.NONE);
	}
	_resizeColor(renderTarget, glRenderTarget) {
		const source = renderTarget.colorAttachments[0].texture;
		glRenderTarget._attachedMipLevel = 0;
		glRenderTarget._attachedLayer = 0;
		renderTarget.colorAttachments.forEach((colorAttachment, i) => {
			if (i === 0) return;
			colorAttachment.texture.resize(source.width, source.height, source._resolution);
		});
		if (glRenderTarget.msaa) {
			const renderer = this._renderer;
			const gl = renderer.gl;
			gl.bindFramebuffer(gl.FRAMEBUFFER, glRenderTarget.framebuffer);
			renderTarget.colorAttachments.forEach((colorAttachment, i) => {
				gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.RENDERBUFFER, renderer.texture.getMsaaRenderBuffer(colorAttachment.texture));
			});
		}
	}
	/**
	* Attaches the samples of an MSAA target's depth/stencil texture to its framebuffer, which is bound. They
	* are kept in a renderbuffer with the texture (see GlTextureSystem.getMsaaRenderBuffer), so every MSAA
	* target over the texture tests and writes the same depth. Runs every pass: getting the renderbuffer marks
	* the texture used, which nothing else does as the target never binds it, so the GC can't unload samples
	* in use; and it follows the texture's size, reallocating the storage after a resize.
	* @param renderTarget - the target, which has a depth/stencil texture
	* @param glRenderTarget - its backend target
	*/
	_attachMsaaDepthStencil(renderTarget, glRenderTarget) {
		const gl = this._renderer.gl;
		const textures = this._renderer.texture;
		const source = renderTarget.depthStencilAttachment.texture;
		const ownRenderBuffer = glRenderTarget.depthStencilRenderBuffer;
		if (ownRenderBuffer) {
			const glTexture = textures.getGlSource(source);
			if (!glTexture.msaaRenderBuffer && glTexture.internalFormat === gl.DEPTH24_STENCIL8) {
				glTexture.msaaRenderBuffer = ownRenderBuffer;
				glTexture.msaaWidth = glRenderTarget.width;
				glTexture.msaaHeight = glRenderTarget.height;
				glRenderTarget._attachedDepthStencilRenderBuffer = ownRenderBuffer;
			} else gl.deleteRenderbuffer(ownRenderBuffer);
			glRenderTarget.depthStencilRenderBuffer = null;
		}
		const renderBuffer = textures.getMsaaRenderBuffer(source);
		if (glRenderTarget._attachedDepthStencilRenderBuffer !== renderBuffer) {
			glRenderTarget._attachedDepthStencilRenderBuffer = renderBuffer;
			gl.framebufferRenderbuffer(gl.FRAMEBUFFER, this._getDepthStencilAttachmentPoint(renderTarget), gl.RENDERBUFFER, renderBuffer);
		}
	}
	_attachDepthStencilTexture(renderTarget, mipLevel, layer) {
		const renderer = this._renderer;
		const gl = renderer.gl;
		const source = renderTarget.depthStencilAttachment.texture;
		const glSource = renderer.texture.getGlSource(source);
		const glTexture = glSource.texture;
		const attachment = this._getDepthStencilAttachmentPoint(renderTarget);
		if (glSource.target === gl.TEXTURE_2D) gl.framebufferTexture2D(gl.FRAMEBUFFER, attachment, gl.TEXTURE_2D, glTexture, mipLevel);
		else if (glSource.target === gl.TEXTURE_2D_ARRAY || glSource.target === gl.TEXTURE_3D) gl.framebufferTextureLayer(gl.FRAMEBUFFER, attachment, glTexture, mipLevel, layer);
		else if (glSource.target === gl.TEXTURE_CUBE_MAP) gl.framebufferTexture2D(gl.FRAMEBUFFER, attachment, gl.TEXTURE_CUBE_MAP_POSITIVE_X + layer, glTexture, mipLevel);
	}
	/**
	* The framebuffer attachment point for a target's depth/stencil buffer. It must match the
	* buffer's aspects, or the framebuffer is incomplete.
	* @param renderTarget - the target whose depth/stencil buffer is being attached
	*/
	_getDepthStencilAttachmentPoint(renderTarget) {
		const gl = this._renderer.gl;
		const format = renderTarget.depthStencilAttachment.texture.format;
		if (format === "depth24plus-stencil8" || format === "depth32float-stencil8") return gl.DEPTH_STENCIL_ATTACHMENT;
		if (format === "stencil8") return gl.STENCIL_ATTACHMENT;
		return gl.DEPTH_ATTACHMENT;
	}
	_initStencil(glRenderTarget) {
		if (glRenderTarget.framebuffer === null) return;
		const gl = this._renderer.gl;
		const depthStencilRenderBuffer = gl.createRenderbuffer();
		glRenderTarget.depthStencilRenderBuffer = depthStencilRenderBuffer;
		gl.bindRenderbuffer(gl.RENDERBUFFER, depthStencilRenderBuffer);
		gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_STENCIL_ATTACHMENT, gl.RENDERBUFFER, depthStencilRenderBuffer);
		this._resizeStencil(glRenderTarget);
	}
	_resizeStencil(glRenderTarget) {
		const gl = this._renderer.gl;
		gl.bindRenderbuffer(gl.RENDERBUFFER, glRenderTarget.depthStencilRenderBuffer);
		if (glRenderTarget.msaa) gl.renderbufferStorageMultisample(gl.RENDERBUFFER, 4, gl.DEPTH24_STENCIL8, glRenderTarget.width, glRenderTarget.height);
		else gl.renderbufferStorage(gl.RENDERBUFFER, this._renderer.context.webGLVersion === 2 ? gl.DEPTH24_STENCIL8 : gl.DEPTH_STENCIL, glRenderTarget.width, glRenderTarget.height);
	}
	prerender(renderTarget) {
		if (renderTarget.colorAttachments.length === 0) return;
		const resource = renderTarget.colorAttachments[0].texture.resource;
		if (this._renderer.context.multiView && CanvasSource.test(resource)) this._renderer.context.ensureCanvasSize(resource);
	}
	postrender(renderTarget) {
		if (!this._renderer.context.multiView || renderTarget.colorAttachments.length === 0) return;
		const colorTexture = renderTarget.colorAttachments[0].texture;
		if (CanvasSource.test(colorTexture.resource)) {
			const contextCanvas = this._renderer.context.canvas;
			const canvasSource = colorTexture;
			canvasSource.context2D.drawImage(contextCanvas, 0, canvasSource.pixelHeight - contextCanvas.height);
		}
	}
	/**
	* Forget the GL-call caches (framebuffer binding, viewport, clear color) so the next pass
	* re-applies them. Called via the renderer's `resetState` runner when external GL code may
	* have changed state behind our back.
	*/
	resetState() {
		this._boundFramebuffer = void 0;
		this._viewPortCache = new Rectangle();
		this._clearColorCache = [
			0,
			0,
			0,
			0
		];
	}
	/**
	* Binds a framebuffer to `gl.FRAMEBUFFER`, skipping the call when it is already bound.
	* The single blessed way to bind a framebuffer — keeps {@link _boundFramebuffer} coherent.
	* @param framebuffer - the framebuffer to bind
	* @internal
	*/
	bindFramebuffer(framebuffer) {
		if (this._boundFramebuffer === framebuffer) return;
		this._boundFramebuffer = framebuffer;
		this._renderer.gl.bindFramebuffer(this._renderer.gl.FRAMEBUFFER, framebuffer);
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/renderTarget/GlRenderTargetSystem.mjs
var GlRenderTargetSystem = class extends RenderTargetSystem {
	constructor(renderer) {
		super(renderer);
		this.adaptor = new GlRenderTargetAdaptor();
		this.adaptor.init(renderer, this);
	}
	/** Called via the renderer's `resetState` runner when mixing Pixi with external GL code. */
	resetState() {
		this.adaptor.resetState();
	}
};
/** @ignore */
GlRenderTargetSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "renderTarget"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/shared/texture/TextureView.mjs
var TextureView = class extends eventemitter3_default {
	/**
	* @param source - The texture source to view.
	* @param viewDescriptor - The WebGPU texture view descriptor.
	*/
	constructor(source, viewDescriptor) {
		super();
		/** The type of resource this is (for BindGroup compatibility). */
		this._resourceType = "textureView";
		/** Unique ID for this resource. */
		this._resourceId = uid("resource");
		this.source = source;
		this.viewDescriptor = viewDescriptor;
		this._onChange = this._onChange.bind(this);
		this._onDestroy = this._onDestroy.bind(this);
		this.source.on("change", this._onChange);
		this.source.on("destroy", this._onDestroy);
	}
	_onChange() {
		this.emit("change", this);
	}
	_onDestroy() {
		this.destroy();
	}
	/** Returns whether the underlying source is destroyed. */
	get destroyed() {
		return this.source.destroyed;
	}
	/** Destroys the view and cleans up event listeners. */
	destroy() {
		if (this.source) {
			this.source.off("change", this._onChange);
			this.source.off("destroy", this._onDestroy);
		}
		this.emit("destroy", this);
		this.removeAllListeners();
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/GenerateShaderSyncCode.mjs
function invert(layout) {
	const names = {};
	for (const name in layout) names[layout[name]] = name;
	return names;
}
function generateShaderSyncCode(shader, shaderSystem) {
	const funcFragments = [];
	const headerFragments = [`
        var g = s.groups;
        var sS = r.shader;
        var p = s.glProgram;
        var ugS = r.uniformGroup;
        var resources;
    `];
	let addedTextureSystem = false;
	let textureCount = 0;
	const programData = shaderSystem._getProgramData(shader.glProgram);
	for (const i in shader.groups) {
		const group = shader.groups[i];
		const bindingNames = group.layout ? invert(group.layout) : shader._uniformBindMap[i];
		funcFragments.push(`
            resources = g[${i}].resources;
        `);
		for (const j in group.resources) {
			const resource = group.resources[j];
			if (resource instanceof UniformGroup && !resource.ubo) funcFragments.push(`
                    ugS.updateUniformGroup(resources[${j}], p, sD);
                `);
			else if (resource instanceof UniformGroup || resource instanceof BufferResource) {
				const resName = bindingNames[Number(j)];
				if (shader.glProgram._uniformBlockData[resName]) funcFragments.push(`
                        sS.bindUniformBlock(
                            resources[${j}],
                            '${resName}'
                        );
                    `);
			} else if (resource instanceof TextureSource || resource instanceof TextureView) {
				const uniformName = bindingNames[Number(j)];
				const uniformData = programData.uniformData[uniformName];
				if (uniformData) {
					if (!addedTextureSystem) {
						addedTextureSystem = true;
						headerFragments.push(`
                        var tS = r.texture;
                        `);
					}
					shaderSystem._gl.uniform1i(uniformData.location, textureCount);
					funcFragments.push(`
                        tS.bind(resources[${j}], ${textureCount});
                    `);
					textureCount++;
				}
			}
		}
	}
	const functionSource = [...headerFragments, ...funcFragments].join("\n");
	return new Function("r", "s", "sD", functionSource);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/GlProgramData.mjs
var GlProgramData = class {
	/**
	* Makes a new Pixi program.
	* @param program - webgl program
	* @param uniformData - uniforms
	*/
	constructor(program, uniformData) {
		this.program = program;
		this.uniformData = uniformData;
		this.uniformGroups = {};
		this.uniformDirtyGroups = {};
	}
	/** Destroys this program. */
	destroy() {
		this.uniformData = null;
		this.uniformGroups = null;
		this.uniformDirtyGroups = null;
		this.program = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/program/compileShader.mjs
function compileShader(gl, type, src) {
	const shader = gl.createShader(type);
	gl.shaderSource(shader, src);
	gl.compileShader(shader);
	return shader;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/program/defaultValue.mjs
function booleanArray(size) {
	const array = new Array(size);
	for (let i = 0; i < array.length; i++) array[i] = false;
	return array;
}
function defaultValue(type, size) {
	switch (type) {
		case "float": return 0;
		case "vec2": return new Float32Array(2 * size);
		case "vec3": return new Float32Array(3 * size);
		case "vec4": return new Float32Array(4 * size);
		case "int":
		case "uint":
		case "sampler2D":
		case "sampler2DArray":
		case "sampler3D": return 0;
		case "ivec2": return new Int32Array(2 * size);
		case "ivec3": return new Int32Array(3 * size);
		case "ivec4": return new Int32Array(4 * size);
		case "uvec2": return new Uint32Array(2 * size);
		case "uvec3": return new Uint32Array(3 * size);
		case "uvec4": return new Uint32Array(4 * size);
		case "bool": return false;
		case "bvec2": return booleanArray(2 * size);
		case "bvec3": return booleanArray(3 * size);
		case "bvec4": return booleanArray(4 * size);
		case "mat2": return new Float32Array([
			1,
			0,
			0,
			1
		]);
		case "mat3": return new Float32Array([
			1,
			0,
			0,
			0,
			1,
			0,
			0,
			0,
			1
		]);
		case "mat4": return new Float32Array([
			1,
			0,
			0,
			0,
			0,
			1,
			0,
			0,
			0,
			0,
			1,
			0,
			0,
			0,
			0,
			1
		]);
	}
	return null;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/program/mapType.mjs
var GL_TABLE = null;
var GL_TO_GLSL_TYPES = {
	FLOAT: "float",
	FLOAT_VEC2: "vec2",
	FLOAT_VEC3: "vec3",
	FLOAT_VEC4: "vec4",
	INT: "int",
	INT_VEC2: "ivec2",
	INT_VEC3: "ivec3",
	INT_VEC4: "ivec4",
	UNSIGNED_INT: "uint",
	UNSIGNED_INT_VEC2: "uvec2",
	UNSIGNED_INT_VEC3: "uvec3",
	UNSIGNED_INT_VEC4: "uvec4",
	BOOL: "bool",
	BOOL_VEC2: "bvec2",
	BOOL_VEC3: "bvec3",
	BOOL_VEC4: "bvec4",
	FLOAT_MAT2: "mat2",
	FLOAT_MAT3: "mat3",
	FLOAT_MAT4: "mat4",
	SAMPLER_2D: "sampler2D",
	INT_SAMPLER_2D: "sampler2D",
	UNSIGNED_INT_SAMPLER_2D: "sampler2D",
	SAMPLER_2D_SHADOW: "sampler2DShadow",
	SAMPLER_CUBE: "samplerCube",
	INT_SAMPLER_CUBE: "samplerCube",
	UNSIGNED_INT_SAMPLER_CUBE: "samplerCube",
	SAMPLER_CUBE_SHADOW: "samplerCubeShadow",
	SAMPLER_2D_ARRAY: "sampler2DArray",
	INT_SAMPLER_2D_ARRAY: "sampler2DArray",
	UNSIGNED_INT_SAMPLER_2D_ARRAY: "sampler2DArray",
	SAMPLER_2D_ARRAY_SHADOW: "sampler2DArrayShadow",
	SAMPLER_3D: "sampler3D",
	INT_SAMPLER_3D: "sampler3D",
	UNSIGNED_INT_SAMPLER_3D: "sampler3D"
};
var GLSL_TO_VERTEX_TYPES = {
	float: "float32",
	vec2: "float32x2",
	vec3: "float32x3",
	vec4: "float32x4",
	int: "sint32",
	ivec2: "sint32x2",
	ivec3: "sint32x3",
	ivec4: "sint32x4",
	uint: "uint32",
	uvec2: "uint32x2",
	uvec3: "uint32x3",
	uvec4: "uint32x4",
	bool: "uint32",
	bvec2: "uint32x2",
	bvec3: "uint32x3",
	bvec4: "uint32x4"
};
function mapType(gl, type) {
	if (!GL_TABLE) {
		const typeNames = Object.keys(GL_TO_GLSL_TYPES);
		GL_TABLE = {};
		for (let i = 0; i < typeNames.length; ++i) {
			const tn = typeNames[i];
			GL_TABLE[gl[tn]] = GL_TO_GLSL_TYPES[tn];
		}
	}
	return GL_TABLE[type];
}
function mapGlToVertexFormat(gl, type) {
	return GLSL_TO_VERTEX_TYPES[mapType(gl, type)] || "float32";
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/program/extractAttributesFromGlProgram.mjs
function extractAttributesFromGlProgram(program, gl, sortAttributes = false) {
	const attributes = {};
	const totalAttributes = gl.getProgramParameter(program, gl.ACTIVE_ATTRIBUTES);
	for (let i = 0; i < totalAttributes; i++) {
		const attribData = gl.getActiveAttrib(program, i);
		if (attribData.name.startsWith("gl_")) continue;
		const format = mapGlToVertexFormat(gl, attribData.type);
		attributes[attribData.name] = {
			location: 0,
			format,
			stride: getAttributeInfoFromFormat(format).stride,
			offset: 0,
			instance: false,
			start: 0
		};
	}
	const keys = Object.keys(attributes);
	if (sortAttributes) {
		keys.sort((a, b) => a > b ? 1 : -1);
		for (let i = 0; i < keys.length; i++) {
			attributes[keys[i]].location = i;
			gl.bindAttribLocation(program, i, keys[i]);
		}
		gl.linkProgram(program);
	} else for (let i = 0; i < keys.length; i++) attributes[keys[i]].location = gl.getAttribLocation(program, keys[i]);
	return attributes;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/program/getUboData.mjs
function getUboData(program, gl, firstBinding = 0) {
	if (!gl.ACTIVE_UNIFORM_BLOCKS) return {};
	const uniformBlocks = {};
	const totalUniformsBlocks = gl.getProgramParameter(program, gl.ACTIVE_UNIFORM_BLOCKS);
	for (let i = 0; i < totalUniformsBlocks; i++) {
		const name = gl.getActiveUniformBlockName(program, i);
		const uniformBlockIndex = gl.getUniformBlockIndex(program, name);
		const size = gl.getActiveUniformBlockParameter(program, i, gl.UNIFORM_BLOCK_DATA_SIZE);
		uniformBlocks[name] = {
			name,
			index: uniformBlockIndex,
			binding: uniformBlockIndex + firstBinding,
			size
		};
	}
	return uniformBlocks;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/program/getUniformData.mjs
function getUniformData(program, gl) {
	const uniforms = {};
	const totalUniforms = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS);
	for (let i = 0; i < totalUniforms; i++) {
		const uniformData = gl.getActiveUniform(program, i);
		const name = uniformData.name.replace(/\[.*?\]$/, "");
		const isArray = !!uniformData.name.match(/\[.*?\]$/);
		const type = mapType(gl, uniformData.type);
		uniforms[name] = {
			name,
			index: i,
			type,
			size: uniformData.size,
			isArray,
			value: defaultValue(type, uniformData.size)
		};
	}
	return uniforms;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/program/logProgramError.mjs
function logPrettyShaderError(gl, shader) {
	const rawSource = gl.getShaderSource(shader);
	if (rawSource === null) {
		console.error("PixiJS Error: Could not retrieve shader source (WebGL context may be lost).");
		return;
	}
	const shaderSrc = rawSource.split("\n").map((line, index) => `${index}: ${line}`);
	const shaderLog = gl.getShaderInfoLog(shader) ?? "";
	const splitShader = shaderLog.split("\n");
	const dedupe = {};
	const lineNumbers = splitShader.map((line) => parseFloat(line.replace(/^ERROR\: 0\:([\d]+)\:.*$/, "$1"))).filter((n) => {
		if (n && !dedupe[n]) {
			dedupe[n] = true;
			return true;
		}
		return false;
	});
	const logArgs = [""];
	lineNumbers.forEach((number) => {
		shaderSrc[number - 1] = `%c${shaderSrc[number - 1]}%c`;
		logArgs.push("background: #FF0000; color:#FFFFFF; font-size: 10px", "font-size: 10px");
	});
	logArgs[0] = shaderSrc.join("\n");
	console.error(shaderLog);
	console.groupCollapsed("click to view full shader code");
	console.warn(...logArgs);
	console.groupEnd();
}
function logProgramError(gl, program, vertexShader, fragmentShader) {
	if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
		if (!gl.getShaderParameter(vertexShader, gl.COMPILE_STATUS)) logPrettyShaderError(gl, vertexShader);
		if (!gl.getShaderParameter(fragmentShader, gl.COMPILE_STATUS)) logPrettyShaderError(gl, fragmentShader);
		console.error("PixiJS Error: Could not initialize shader.");
		if (gl.getProgramInfoLog(program) !== "") console.warn("PixiJS Warning: gl.getProgramInfoLog()", gl.getProgramInfoLog(program));
	}
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/program/generateProgram.mjs
function generateProgram(gl, program) {
	const glVertShader = compileShader(gl, gl.VERTEX_SHADER, program.vertex);
	const glFragShader = compileShader(gl, gl.FRAGMENT_SHADER, program.fragment);
	const webGLProgram = gl.createProgram();
	gl.attachShader(webGLProgram, glVertShader);
	gl.attachShader(webGLProgram, glFragShader);
	const transformFeedbackVaryings = program.transformFeedbackVaryings;
	if (transformFeedbackVaryings) {
		if (typeof gl.transformFeedbackVaryings !== "function") warn(`TransformFeedback is not supported but TransformFeedbackVaryings are given.`);
		else gl.transformFeedbackVaryings(webGLProgram, transformFeedbackVaryings.names, transformFeedbackVaryings.bufferMode === "separate" ? gl.SEPARATE_ATTRIBS : gl.INTERLEAVED_ATTRIBS);
	}
	gl.linkProgram(webGLProgram);
	if (!gl.getProgramParameter(webGLProgram, gl.LINK_STATUS)) logProgramError(gl, webGLProgram, glVertShader, glFragShader);
	program._attributeData = extractAttributesFromGlProgram(webGLProgram, gl, !/^[ \t]*#[ \t]*version[ \t]+300[ \t]+es[ \t]*$/m.test(program.vertex));
	program._uniformData = getUniformData(webGLProgram, gl);
	program._uniformBlockData = getUboData(webGLProgram, gl, transformFeedbackVaryings ? 1 : 0);
	for (const name in program._uniformBlockData) {
		const { index, binding } = program._uniformBlockData[name];
		gl.uniformBlockBinding(webGLProgram, index, binding);
	}
	gl.deleteShader(glVertShader);
	gl.deleteShader(glFragShader);
	const uniformData = {};
	for (const i in program._uniformData) {
		const data = program._uniformData[i];
		uniformData[i] = {
			location: gl.getUniformLocation(webGLProgram, i),
			value: defaultValue(data.type, data.size)
		};
	}
	return new GlProgramData(webGLProgram, uniformData);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/GlShaderSystem.mjs
var defaultSyncData = { textureCount: 0 };
var GlShaderSystem = class {
	constructor(renderer) {
		/** @internal */
		this._activeProgram = null;
		this._programDataHash = /* @__PURE__ */ Object.create(null);
		this._shaderSyncFunctions = /* @__PURE__ */ Object.create(null);
		this._renderer = renderer;
	}
	contextChange(gl) {
		this._gl = gl;
		this._programDataHash = /* @__PURE__ */ Object.create(null);
		this._shaderSyncFunctions = /* @__PURE__ */ Object.create(null);
		this._activeProgram = null;
	}
	/**
	* Changes the current shader to the one given in parameter.
	* @param shader - the new shader
	* @param skipSync - false if the shader should automatically sync its uniforms.
	* @returns the glProgram that belongs to the shader.
	*/
	bind(shader, skipSync) {
		this._setProgram(shader.glProgram);
		if (skipSync) return;
		defaultSyncData.textureCount = 0;
		let syncFunction = this._shaderSyncFunctions[shader.glProgram._key];
		if (!syncFunction) syncFunction = this._shaderSyncFunctions[shader.glProgram._key] = this._generateShaderSync(shader, this);
		syncFunction(this._renderer, shader, defaultSyncData);
	}
	/**
	* Updates the uniform group.
	* @param uniformGroup - the uniform group to update
	*/
	updateUniformGroup(uniformGroup) {
		this._renderer.uniformGroup.updateUniformGroup(uniformGroup, this._activeProgram, defaultSyncData);
	}
	/**
	* Binds a uniform block to the shader.
	* @param uniformGroup - the uniform group to bind
	* @param name - the name of the uniform block
	*/
	bindUniformBlock(uniformGroup, name) {
		const bufferSystem = this._renderer.buffer;
		const { binding } = this._activeProgram._uniformBlockData[name];
		const isBufferResource = uniformGroup._bufferResource;
		if (!isBufferResource) this._renderer.ubo.updateUniformGroup(uniformGroup);
		const glBuffer = bufferSystem.updateBuffer(uniformGroup.buffer);
		if (!isBufferResource) {
			bufferSystem.bindBufferBase(glBuffer, binding);
			return;
		}
		const { offset, size } = uniformGroup;
		if (offset === 0 && (size === void 0 || size === glBuffer.byteLength)) {
			bufferSystem.bindBufferBase(glBuffer, binding);
			return;
		}
		const alignment = this._renderer.limits.minUniformBufferOffsetAlignment;
		if (offset % alignment !== 0) warn(`[GlShaderSystem] uniform block "${name}" has a BufferResource offset of ${offset}, which is not a multiple of renderer.limits.minUniformBufferOffsetAlignment (${alignment}). WebGL will not bind it.`);
		bufferSystem.bindBufferRange(glBuffer, binding, offset, size);
	}
	_setProgram(program) {
		if (this._activeProgram === program) return;
		this._activeProgram = program;
		const programData = this._getProgramData(program);
		this._gl.useProgram(programData.program);
		this._renderer.renderTarget.adaptor.setFragmentOutputs(program);
	}
	/**
	* @param program - the program to get the data for
	* @internal
	*/
	_getProgramData(program) {
		return this._programDataHash[program._key] || this._createProgramData(program);
	}
	_createProgramData(program) {
		const key = program._key;
		this._programDataHash[key] = generateProgram(this._gl, program);
		return this._programDataHash[key];
	}
	destroy() {
		for (const key of Object.keys(this._programDataHash)) this._programDataHash[key].destroy();
		this._programDataHash = null;
		this._shaderSyncFunctions = null;
		this._activeProgram = null;
		this._renderer = null;
		this._gl = null;
	}
	/**
	* Creates a function that can be executed that will sync the shader as efficiently as possible.
	* Overridden by the unsafe eval package if you don't want eval used in your project.
	* @param shader - the shader to generate the sync function for
	* @param shaderSystem - the shader system to use
	* @returns - the generated sync function
	* @ignore
	*/
	_generateShaderSync(shader, shaderSystem) {
		return generateShaderSyncCode(shader, shaderSystem);
	}
	resetState() {
		this._activeProgram = null;
	}
};
/** @ignore */
GlShaderSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "shader"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/utils/generateUniformsSyncTypes.mjs
var UNIFORM_TO_SINGLE_SETTERS = {
	f32: `if (cv !== v) {
            cu.value = v;
            gl.uniform1f(location, v);
        }`,
	"vec2<f32>": `if (cv[0] !== v[0] || cv[1] !== v[1]) {
            cv[0] = v[0];
            cv[1] = v[1];
            gl.uniform2f(location, v[0], v[1]);
        }`,
	"vec3<f32>": `if (cv[0] !== v[0] || cv[1] !== v[1] || cv[2] !== v[2]) {
            cv[0] = v[0];
            cv[1] = v[1];
            cv[2] = v[2];
            gl.uniform3f(location, v[0], v[1], v[2]);
        }`,
	"vec4<f32>": `if (cv[0] !== v[0] || cv[1] !== v[1] || cv[2] !== v[2] || cv[3] !== v[3]) {
            cv[0] = v[0];
            cv[1] = v[1];
            cv[2] = v[2];
            cv[3] = v[3];
            gl.uniform4f(location, v[0], v[1], v[2], v[3]);
        }`,
	i32: `if (cv !== v) {
            cu.value = v;
            gl.uniform1i(location, v);
        }`,
	"vec2<i32>": `if (cv[0] !== v[0] || cv[1] !== v[1]) {
            cv[0] = v[0];
            cv[1] = v[1];
            gl.uniform2i(location, v[0], v[1]);
        }`,
	"vec3<i32>": `if (cv[0] !== v[0] || cv[1] !== v[1] || cv[2] !== v[2]) {
            cv[0] = v[0];
            cv[1] = v[1];
            cv[2] = v[2];
            gl.uniform3i(location, v[0], v[1], v[2]);
        }`,
	"vec4<i32>": `if (cv[0] !== v[0] || cv[1] !== v[1] || cv[2] !== v[2] || cv[3] !== v[3]) {
            cv[0] = v[0];
            cv[1] = v[1];
            cv[2] = v[2];
            cv[3] = v[3];
            gl.uniform4i(location, v[0], v[1], v[2], v[3]);
        }`,
	u32: `if (cv !== v) {
            cu.value = v;
            gl.uniform1ui(location, v);
        }`,
	"vec2<u32>": `if (cv[0] !== v[0] || cv[1] !== v[1]) {
            cv[0] = v[0];
            cv[1] = v[1];
            gl.uniform2ui(location, v[0], v[1]);
        }`,
	"vec3<u32>": `if (cv[0] !== v[0] || cv[1] !== v[1] || cv[2] !== v[2]) {
            cv[0] = v[0];
            cv[1] = v[1];
            cv[2] = v[2];
            gl.uniform3ui(location, v[0], v[1], v[2]);
        }`,
	"vec4<u32>": `if (cv[0] !== v[0] || cv[1] !== v[1] || cv[2] !== v[2] || cv[3] !== v[3]) {
            cv[0] = v[0];
            cv[1] = v[1];
            cv[2] = v[2];
            cv[3] = v[3];
            gl.uniform4ui(location, v[0], v[1], v[2], v[3]);
        }`,
	bool: `if (cv !== v) {
            cu.value = v;
            gl.uniform1i(location, v);
        }`,
	"vec2<bool>": `if (cv[0] !== v[0] || cv[1] !== v[1]) {
            cv[0] = v[0];
            cv[1] = v[1];
            gl.uniform2i(location, v[0], v[1]);
        }`,
	"vec3<bool>": `if (cv[0] !== v[0] || cv[1] !== v[1] || cv[2] !== v[2]) {
            cv[0] = v[0];
            cv[1] = v[1];
            cv[2] = v[2];
            gl.uniform3i(location, v[0], v[1], v[2]);
        }`,
	"vec4<bool>": `if (cv[0] !== v[0] || cv[1] !== v[1] || cv[2] !== v[2] || cv[3] !== v[3]) {
            cv[0] = v[0];
            cv[1] = v[1];
            cv[2] = v[2];
            cv[3] = v[3];
            gl.uniform4i(location, v[0], v[1], v[2], v[3]);
        }`,
	"mat2x2<f32>": `gl.uniformMatrix2fv(location, false, v);`,
	"mat3x3<f32>": `gl.uniformMatrix3fv(location, false, v);`,
	"mat4x4<f32>": `gl.uniformMatrix4fv(location, false, v);`
};
var UNIFORM_TO_ARRAY_SETTERS = {
	f32: `gl.uniform1fv(location, v);`,
	"vec2<f32>": `gl.uniform2fv(location, v);`,
	"vec3<f32>": `gl.uniform3fv(location, v);`,
	"vec4<f32>": `gl.uniform4fv(location, v);`,
	"mat2x2<f32>": `gl.uniformMatrix2fv(location, false, v);`,
	"mat3x3<f32>": `gl.uniformMatrix3fv(location, false, v);`,
	"mat4x4<f32>": `gl.uniformMatrix4fv(location, false, v);`,
	i32: `gl.uniform1iv(location, v);`,
	"vec2<i32>": `gl.uniform2iv(location, v);`,
	"vec3<i32>": `gl.uniform3iv(location, v);`,
	"vec4<i32>": `gl.uniform4iv(location, v);`,
	u32: `gl.uniform1iv(location, v);`,
	"vec2<u32>": `gl.uniform2iv(location, v);`,
	"vec3<u32>": `gl.uniform3iv(location, v);`,
	"vec4<u32>": `gl.uniform4iv(location, v);`,
	bool: `gl.uniform1iv(location, v);`,
	"vec2<bool>": `gl.uniform2iv(location, v);`,
	"vec3<bool>": `gl.uniform3iv(location, v);`,
	"vec4<bool>": `gl.uniform4iv(location, v);`
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/utils/generateUniformsSync.mjs
function generateUniformsSync(group, uniformData) {
	const funcFragments = [`
        var v = null;
        var cv = null;
        var cu = null;
        var t = 0;
        var gl = renderer.gl;
        var name = null;
    `];
	for (const i in group.uniforms) {
		if (!uniformData[i]) {
			if (group.uniforms[i] instanceof UniformGroup) {
				if (group.uniforms[i].ubo) funcFragments.push(`
                        renderer.shader.bindUniformBlock(uv.${i}, "${i}");
                    `);
				else funcFragments.push(`
                        renderer.shader.updateUniformGroup(uv.${i});
                    `);
			} else if (group.uniforms[i] instanceof BufferResource) funcFragments.push(`
                        renderer.shader.bindBufferResource(uv.${i}, "${i}");
                    `);
			continue;
		}
		const uniform = group.uniformStructures[i];
		let parsed = false;
		for (let j = 0; j < uniformParsers.length; j++) {
			const parser = uniformParsers[j];
			if (uniform.type === parser.type && parser.test(uniform)) {
				funcFragments.push(`name = "${i}";`, uniformParsers[j].uniform);
				parsed = true;
				break;
			}
		}
		if (!parsed) {
			const template = (uniform.size === 1 ? UNIFORM_TO_SINGLE_SETTERS : UNIFORM_TO_ARRAY_SETTERS)[uniform.type].replace("location", `ud["${i}"].location`);
			funcFragments.push(`
            cu = ud["${i}"];
            cv = cu.value;
            v = uv["${i}"];
            ${template};`);
		}
	}
	return new Function("ud", "uv", "renderer", "syncData", funcFragments.join("\n"));
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/shader/GlUniformGroupSystem.mjs
var GlUniformGroupSystem = class {
	/** @param renderer - The renderer this System works for. */
	constructor(renderer) {
		/** Cache to holds the generated functions. Stored against UniformObjects unique signature. */
		this._cache = {};
		this._uniformGroupSyncHash = {};
		this._renderer = renderer;
		this.gl = null;
		this._cache = {};
	}
	contextChange(gl) {
		this.gl = gl;
	}
	/**
	* Uploads the uniforms values to the currently bound shader.
	* @param group - the uniforms values that be applied to the current shader
	* @param program
	* @param syncData
	* @param syncData.textureCount
	*/
	updateUniformGroup(group, program, syncData) {
		const programData = this._renderer.shader._getProgramData(program);
		if (!group.isStatic || group._dirtyId !== programData.uniformDirtyGroups[group.uid]) {
			programData.uniformDirtyGroups[group.uid] = group._dirtyId;
			this._getUniformSyncFunction(group, program)(programData.uniformData, group.uniforms, this._renderer, syncData);
		}
	}
	/**
	* Overridable by the pixi.js/unsafe-eval package to use static syncUniforms instead.
	* @param group
	* @param program
	*/
	_getUniformSyncFunction(group, program) {
		return this._uniformGroupSyncHash[group._signature]?.[program._key] || this._createUniformSyncFunction(group, program);
	}
	_createUniformSyncFunction(group, program) {
		const uniformGroupSyncHash = this._uniformGroupSyncHash[group._signature] || (this._uniformGroupSyncHash[group._signature] = {});
		const id = this._getSignature(group, program._uniformData, "u");
		if (!this._cache[id]) this._cache[id] = this._generateUniformsSync(group, program._uniformData);
		uniformGroupSyncHash[program._key] = this._cache[id];
		return uniformGroupSyncHash[program._key];
	}
	_generateUniformsSync(group, uniformData) {
		return generateUniformsSync(group, uniformData);
	}
	/**
	* Takes a uniform group and data and generates a unique signature for them.
	* @param group - The uniform group to get signature of
	* @param group.uniforms
	* @param uniformData - Uniform information generated by the shader
	* @param preFix
	* @returns Unique signature of the uniform group
	*/
	_getSignature(group, uniformData, preFix) {
		const uniforms = group.uniforms;
		const strings = [`${preFix}-`];
		for (const i in uniforms) {
			strings.push(i);
			if (uniformData[i]) strings.push(uniformData[i].type);
		}
		return strings.join("-");
	}
	/** Destroys this System and removes all its textures. */
	destroy() {
		this._renderer = null;
		this._cache = null;
	}
};
/** @ignore */
GlUniformGroupSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "uniformGroup"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/state/mapWebGLBlendModesToPixi.mjs
function mapWebGLBlendModesToPixi(gl) {
	const blendMap = {};
	blendMap.normal = [gl.ONE, gl.ONE_MINUS_SRC_ALPHA];
	blendMap.add = [gl.ONE, gl.ONE];
	blendMap.multiply = [
		gl.DST_COLOR,
		gl.ONE_MINUS_SRC_ALPHA,
		gl.ONE,
		gl.ONE_MINUS_SRC_ALPHA
	];
	blendMap.screen = [
		gl.ONE,
		gl.ONE_MINUS_SRC_COLOR,
		gl.ONE,
		gl.ONE_MINUS_SRC_ALPHA
	];
	blendMap.none = [0, 0];
	blendMap["normal-npm"] = [
		gl.SRC_ALPHA,
		gl.ONE_MINUS_SRC_ALPHA,
		gl.ONE,
		gl.ONE_MINUS_SRC_ALPHA
	];
	blendMap["add-npm"] = [
		gl.SRC_ALPHA,
		gl.ONE,
		gl.ONE,
		gl.ONE
	];
	blendMap["screen-npm"] = [
		gl.SRC_ALPHA,
		gl.ONE_MINUS_SRC_COLOR,
		gl.ONE,
		gl.ONE_MINUS_SRC_ALPHA
	];
	blendMap.erase = [gl.ZERO, gl.ONE_MINUS_SRC_ALPHA];
	if (!(gl instanceof DOMAdapter.get().getWebGLRenderingContext())) {
		blendMap.min = [
			gl.ONE,
			gl.ONE,
			gl.ONE,
			gl.ONE,
			gl.MIN,
			gl.MIN
		];
		blendMap.max = [
			gl.ONE,
			gl.ONE,
			gl.ONE,
			gl.ONE,
			gl.MAX,
			gl.MAX
		];
	} else {
		const ext = gl.getExtension("EXT_blend_minmax");
		if (ext) {
			blendMap.min = [
				gl.ONE,
				gl.ONE,
				gl.ONE,
				gl.ONE,
				ext.MIN_EXT,
				ext.MIN_EXT
			];
			blendMap.max = [
				gl.ONE,
				gl.ONE,
				gl.ONE,
				gl.ONE,
				ext.MAX_EXT,
				ext.MAX_EXT
			];
		}
	}
	return blendMap;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/state/GlStateSystem.mjs
var { BLEND, OFFSET, CULLING, DEPTH_TEST, WINDING, DEPTH_MASK } = STATE_BITS;
var _GlStateSystem = class _GlStateSystem {
	constructor(renderer) {
		/**
		* Whether to invert the front face when rendering
		* This is used for render textures where the Y-coordinate is flipped
		* @default false
		*/
		this._invertFrontFace = false;
		this._renderer = renderer;
		this.gl = null;
		this.stateId = 0;
		this.polygonOffset = 0;
		this.blendMode = "none";
		this._blendEq = false;
		this.map = [];
		this.map[BLEND] = this.setBlend;
		this.map[OFFSET] = this.setOffset;
		this.map[CULLING] = this.setCullFace;
		this.map[DEPTH_TEST] = this.setDepthTest;
		this.map[WINDING] = this.setFrontFace;
		this.map[DEPTH_MASK] = this.setDepthMask;
		this.checks = [];
		this.defaultState = State.for2d();
		renderer.renderTarget.onRenderTargetChange.add(this);
	}
	onRenderTargetChange(renderTarget) {
		this._invertFrontFace = this._renderer.renderTarget.isFrontFaceInverted(renderTarget, renderTarget.flipY);
		if (this._cullFace) this.setFrontFace(this._frontFace);
		else this._frontFaceDirty = true;
	}
	contextChange(gl) {
		this.gl = gl;
		this.blendModesMap = mapWebGLBlendModesToPixi(gl);
		this.resetState();
	}
	/**
	* Sets the current state
	* @param {*} state - The state to set.
	*/
	set(state) {
		state || (state = this.defaultState);
		if (this.stateId !== state.data) {
			let diff = this.stateId ^ state.data;
			let i = 0;
			while (diff) {
				if (diff & 1) this.map[i].call(this, !!(state.data & 1 << i));
				diff >>= 1;
				i++;
			}
			this.stateId = state.data;
		}
		for (let i = 0; i < this.checks.length; i++) this.checks[i](this, state);
	}
	/**
	* Sets the state, when previous state is unknown.
	* @param {*} state - The state to set
	*/
	forceState(state) {
		state || (state = this.defaultState);
		for (let i = 0; i < this.map.length; i++) this.map[i].call(this, !!(state.data & 1 << i));
		for (let i = 0; i < this.checks.length; i++) this.checks[i](this, state);
		this.stateId = state.data;
	}
	/**
	* Sets whether to enable or disable blending.
	* @param value - Turn on or off WebGl blending.
	*/
	setBlend(value) {
		this._updateCheck(_GlStateSystem._checkBlendMode, value);
		this.gl[value ? "enable" : "disable"](this.gl.BLEND);
	}
	/**
	* Sets whether to enable or disable polygon offset fill.
	* @param value - Turn on or off webgl polygon offset testing.
	*/
	setOffset(value) {
		this._updateCheck(_GlStateSystem._checkPolygonOffset, value);
		this.gl[value ? "enable" : "disable"](this.gl.POLYGON_OFFSET_FILL);
	}
	/**
	* Sets whether to enable or disable depth test.
	* @param value - Turn on or off webgl depth testing.
	*/
	setDepthTest(value) {
		this.gl[value ? "enable" : "disable"](this.gl.DEPTH_TEST);
	}
	/**
	* Sets whether to enable or disable depth mask.
	* @param value - Turn on or off webgl depth mask.
	*/
	setDepthMask(value) {
		this.gl.depthMask(value);
	}
	/**
	* Whether depth writes are currently enabled on the GL context, as last applied by this
	* system. `gl.clear` is masked by this state, so depth clears must consult it.
	* @internal
	*/
	get depthMaskEnabled() {
		return !!(this.stateId & 1 << DEPTH_MASK);
	}
	/**
	* Sets whether to enable or disable cull face.
	* @param {boolean} value - Turn on or off webgl cull face.
	*/
	setCullFace(value) {
		this._cullFace = value;
		this.gl[value ? "enable" : "disable"](this.gl.CULL_FACE);
		if (this._cullFace && this._frontFaceDirty) this.setFrontFace(this._frontFace);
	}
	/**
	* Sets the gl front face.
	* @param {boolean} value - true is clockwise and false is counter-clockwise
	*/
	setFrontFace(value) {
		this._frontFace = value;
		this._frontFaceDirty = false;
		const faceMode = this._invertFrontFace ? !value : value;
		if (this._glFrontFace !== faceMode) {
			this._glFrontFace = faceMode;
			this.gl.frontFace(this.gl[faceMode ? "CW" : "CCW"]);
		}
	}
	/**
	* Sets the blend mode.
	* @param {number} value - The blend mode to set to.
	*/
	setBlendMode(value) {
		if (!this.blendModesMap[value]) value = "normal";
		if (value === this.blendMode) return;
		this.blendMode = value;
		const mode = this.blendModesMap[value];
		const gl = this.gl;
		if (mode.length === 2) gl.blendFunc(mode[0], mode[1]);
		else gl.blendFuncSeparate(mode[0], mode[1], mode[2], mode[3]);
		if (mode.length === 6) {
			this._blendEq = true;
			gl.blendEquationSeparate(mode[4], mode[5]);
		} else if (this._blendEq) {
			this._blendEq = false;
			gl.blendEquationSeparate(gl.FUNC_ADD, gl.FUNC_ADD);
		}
	}
	/**
	* Sets the polygon offset.
	* @param {number} value - the polygon offset
	* @param {number} scale - the polygon offset scale
	*/
	setPolygonOffset(value, scale) {
		this.gl.polygonOffset(value, scale);
	}
	/** Resets all the logic and disables the VAOs. */
	resetState() {
		this._glFrontFace = false;
		this._frontFace = false;
		this._cullFace = false;
		this._frontFaceDirty = false;
		this._invertFrontFace = false;
		this.gl.frontFace(this.gl.CCW);
		this.gl.pixelStorei(this.gl.UNPACK_FLIP_Y_WEBGL, false);
		this.forceState(this.defaultState);
		this._blendEq = true;
		this.blendMode = "";
		this.setBlendMode("normal");
	}
	/**
	* Checks to see which updates should be checked based on which settings have been activated.
	*
	* For example, if blend is enabled then we should check the blend modes each time the state is changed
	* or if polygon fill is activated then we need to check if the polygon offset changes.
	* The idea is that we only check what we have too.
	* @param func - the checking function to add or remove
	* @param value - should the check function be added or removed.
	*/
	_updateCheck(func, value) {
		const index = this.checks.indexOf(func);
		if (value && index === -1) this.checks.push(func);
		else if (!value && index !== -1) this.checks.splice(index, 1);
	}
	/**
	* A private little wrapper function that we call to check the blend mode.
	* @param system - the System to perform the state check on
	* @param state - the state that the blendMode will pulled from
	*/
	static _checkBlendMode(system, state) {
		system.setBlendMode(state.blendMode);
	}
	/**
	* A private little wrapper function that we call to check the polygon offset.
	* @param system - the System to perform the state check on
	* @param state - the state that the blendMode will pulled from
	*/
	static _checkPolygonOffset(system, state) {
		system.setPolygonOffset(1, state.polygonOffset);
	}
	/** @ignore */
	destroy() {
		this.gl = null;
		this.checks.length = 0;
		this._renderer = null;
	}
};
/** @ignore */
_GlStateSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "state"
};
var GlStateSystem = _GlStateSystem;
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/GlTexture.mjs
var GlTexture = class {
	constructor(texture) {
		this.target = GL_TARGETS.TEXTURE_2D;
		/**
		* Bitmask tracking which array layers / sub-targets have been initialized at mip level 0.
		* Used by uploaders that need per-layer allocation semantics (e.g. cube faces).
		* @internal
		*/
		this._layerInitMask = 0;
		/**
		* The samples an antialiased render target draws into this texture through, as WebGL textures can't
		* hold samples. Every render target over the texture shares it (see GlTextureSystem.getMsaaRenderBuffer).
		*/
		this.msaaRenderBuffer = null;
		/**
		* The size `msaaRenderBuffer`'s storage was last allocated at, -1 until it is. This object outlives a
		* resize of its source, so the storage is reallocated when the source's size no longer matches.
		*/
		this.msaaWidth = -1;
		this.msaaHeight = -1;
		this.texture = texture;
		this.width = -1;
		this.height = -1;
		this.type = GL_TYPES.UNSIGNED_BYTE;
		this.internalFormat = GL_FORMATS.RGBA;
		this.format = GL_FORMATS.RGBA;
		this.samplerType = 0;
	}
	destroy() {}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/uploaders/glUploadBufferImageResource.mjs
var tempRects$1 = [
	new Rectangle(),
	new Rectangle(),
	new Rectangle()
];
var glUploadBufferImageResource = {
	id: "buffer",
	upload(source, glTexture, gl, _webGLVersion, targetOverride, forceAllocation = false) {
		const target = targetOverride || glTexture.target;
		const resource = source.resource;
		if (target === GL_TARGETS.TEXTURE_3D || target === GL_TARGETS.TEXTURE_2D_ARRAY) {
			if (forceAllocation || glTexture.width !== source.width || glTexture.height !== source.height) gl.texImage3D(target, 0, glTexture.internalFormat, source.width, source.height, source.depthOrArrayLayers, 0, glTexture.format, glTexture.type, resource);
			else gl.texSubImage3D(target, 0, 0, 0, 0, source.width, source.height, source.depthOrArrayLayers, glTexture.format, glTexture.type, resource);
			glTexture.width = source.width;
			glTexture.height = source.height;
			return;
		}
		const texelCount = source.width * source.height;
		const needsAllocation = forceAllocation || glTexture.width !== source.width || glTexture.height !== source.height;
		const isPartial = source._updateStart > 0 || source._updateEnd < texelCount;
		if (needsAllocation) gl.texImage2D(target, 0, glTexture.internalFormat, source.width, source.height, 0, glTexture.format, glTexture.type, resource);
		else if (isPartial) {
			const elementsPerTexel = resource.length / texelCount;
			const count = getTexelRangeRects(source._updateStart, source._updateEnd, source.width, source.height, tempRects$1);
			for (let i = 0; i < count; i++) {
				const rect = tempRects$1[i];
				const offset = (rect.y * source.width + rect.x) * elementsPerTexel;
				gl.texSubImage2D(target, 0, rect.x, rect.y, rect.width, rect.height, glTexture.format, glTexture.type, resource.subarray(offset, offset + rect.width * rect.height * elementsPerTexel));
			}
		} else gl.texSubImage2D(target, 0, 0, 0, source.width, source.height, glTexture.format, glTexture.type, resource);
		glTexture.width = source.width;
		glTexture.height = source.height;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/uploaders/glUploadCompressedTextureResource.mjs
var compressedFormatMap = {
	"bc1-rgba-unorm": true,
	"bc1-rgba-unorm-srgb": true,
	"bc2-rgba-unorm": true,
	"bc2-rgba-unorm-srgb": true,
	"bc3-rgba-unorm": true,
	"bc3-rgba-unorm-srgb": true,
	"bc4-r-unorm": true,
	"bc4-r-snorm": true,
	"bc5-rg-unorm": true,
	"bc5-rg-snorm": true,
	"bc6h-rgb-ufloat": true,
	"bc6h-rgb-float": true,
	"bc7-rgba-unorm": true,
	"bc7-rgba-unorm-srgb": true,
	"etc2-rgb8unorm": true,
	"etc2-rgb8unorm-srgb": true,
	"etc2-rgb8a1unorm": true,
	"etc2-rgb8a1unorm-srgb": true,
	"etc2-rgba8unorm": true,
	"etc2-rgba8unorm-srgb": true,
	"eac-r11unorm": true,
	"eac-r11snorm": true,
	"eac-rg11unorm": true,
	"eac-rg11snorm": true,
	"astc-4x4-unorm": true,
	"astc-4x4-unorm-srgb": true,
	"astc-5x4-unorm": true,
	"astc-5x4-unorm-srgb": true,
	"astc-5x5-unorm": true,
	"astc-5x5-unorm-srgb": true,
	"astc-6x5-unorm": true,
	"astc-6x5-unorm-srgb": true,
	"astc-6x6-unorm": true,
	"astc-6x6-unorm-srgb": true,
	"astc-8x5-unorm": true,
	"astc-8x5-unorm-srgb": true,
	"astc-8x6-unorm": true,
	"astc-8x6-unorm-srgb": true,
	"astc-8x8-unorm": true,
	"astc-8x8-unorm-srgb": true,
	"astc-10x5-unorm": true,
	"astc-10x5-unorm-srgb": true,
	"astc-10x6-unorm": true,
	"astc-10x6-unorm-srgb": true,
	"astc-10x8-unorm": true,
	"astc-10x8-unorm-srgb": true,
	"astc-10x10-unorm": true,
	"astc-10x10-unorm-srgb": true,
	"astc-12x10-unorm": true,
	"astc-12x10-unorm-srgb": true,
	"astc-12x12-unorm": true,
	"astc-12x12-unorm-srgb": true
};
var glUploadCompressedTextureResource = {
	id: "compressed",
	upload(source, glTexture, gl, _webGLVersion, targetOverride, _forceAllocation) {
		const target = targetOverride ?? glTexture.target;
		gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
		let mipWidth = source.pixelWidth;
		let mipHeight = source.pixelHeight;
		const compressed = !!compressedFormatMap[source.format];
		for (let i = 0; i < source.resource.length; i++) {
			const levelBuffer = source.resource[i];
			if (compressed) gl.compressedTexImage2D(target, i, glTexture.internalFormat, mipWidth, mipHeight, 0, levelBuffer);
			else gl.texImage2D(target, i, glTexture.internalFormat, mipWidth, mipHeight, 0, glTexture.format, glTexture.type, levelBuffer);
			mipWidth = Math.max(mipWidth >> 1, 1);
			mipHeight = Math.max(mipHeight >> 1, 1);
		}
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/uploaders/glUploadCubeTextureResource.mjs
var FACE_ORDER$1 = [
	"right",
	"left",
	"top",
	"bottom",
	"front",
	"back"
];
function createGlUploadCubeTextureResource(uploaders) {
	return {
		id: "cube",
		upload(source, glTexture, gl, webGLVersion) {
			const faces = source.faces;
			for (let faceIndex = 0; faceIndex < FACE_ORDER$1.length; faceIndex++) {
				const face = faces[FACE_ORDER$1[faceIndex]];
				if (!face.resource) continue;
				(uploaders[face.uploadMethodId] || uploaders.image).upload(face, glTexture, gl, webGLVersion, GL_TARGETS.TEXTURE_CUBE_MAP_POSITIVE_X + faceIndex, (glTexture._layerInitMask & 1 << faceIndex) === 0);
				glTexture._layerInitMask |= 1 << faceIndex;
			}
			glTexture.width = source.pixelWidth;
			glTexture.height = source.pixelHeight;
		}
	};
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/uploaders/glUploadImageResource.mjs
var glUploadImageResource = {
	id: "image",
	upload(source, glTexture, gl, webGLVersion, targetOverride, forceAllocation = false) {
		const target = targetOverride || glTexture.target;
		const textureWidth = source.pixelWidth;
		const textureHeight = source.pixelHeight;
		const resourceWidth = source.resourceWidth;
		const resourceHeight = source.resourceHeight;
		const isWebGL2 = webGLVersion === 2;
		const needsAllocation = forceAllocation || glTexture.width !== textureWidth || glTexture.height !== textureHeight;
		const resourceFitsTexture = resourceWidth >= textureWidth && resourceHeight >= textureHeight;
		const resource = source.resource;
		(isWebGL2 ? uploadImageWebGL2 : uploadImageWebGL1)(gl, target, glTexture, textureWidth, textureHeight, resourceWidth, resourceHeight, resource, needsAllocation, resourceFitsTexture);
		glTexture.width = textureWidth;
		glTexture.height = textureHeight;
	}
};
function uploadImageWebGL2(gl, target, glTexture, textureWidth, textureHeight, resourceWidth, resourceHeight, resource, needsAllocation, resourceFitsTexture) {
	if (!resourceFitsTexture) {
		if (needsAllocation) gl.texImage2D(target, 0, glTexture.internalFormat, textureWidth, textureHeight, 0, glTexture.format, glTexture.type, null);
		gl.texSubImage2D(target, 0, 0, 0, resourceWidth, resourceHeight, glTexture.format, glTexture.type, resource);
		return;
	}
	if (!needsAllocation) {
		gl.texSubImage2D(target, 0, 0, 0, glTexture.format, glTexture.type, resource);
		return;
	}
	gl.texImage2D(target, 0, glTexture.internalFormat, textureWidth, textureHeight, 0, glTexture.format, glTexture.type, resource);
}
function uploadImageWebGL1(gl, target, glTexture, textureWidth, textureHeight, _resourceWidth, _resourceHeight, resource, needsAllocation, resourceFitsTexture) {
	if (!resourceFitsTexture) {
		if (needsAllocation) gl.texImage2D(target, 0, glTexture.internalFormat, textureWidth, textureHeight, 0, glTexture.format, glTexture.type, null);
		gl.texSubImage2D(target, 0, 0, 0, glTexture.format, glTexture.type, resource);
		return;
	}
	if (!needsAllocation) {
		gl.texSubImage2D(target, 0, 0, 0, glTexture.format, glTexture.type, resource);
		return;
	}
	gl.texImage2D(target, 0, glTexture.internalFormat, glTexture.format, glTexture.type, resource);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/uploaders/glUploadVideoResource.mjs
var defaultForceAllocation = isSafari();
var glUploadVideoResource = {
	id: "video",
	upload(source, glTexture, gl, webGLVersion, targetOverride, forceAllocation = defaultForceAllocation) {
		if (!source.isValid) {
			const target = targetOverride ?? glTexture.target;
			gl.texImage2D(target, 0, glTexture.internalFormat, 1, 1, 0, glTexture.format, glTexture.type, null);
			return;
		}
		glUploadImageResource.upload(source, glTexture, gl, webGLVersion, targetOverride, forceAllocation);
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/utils/pixiToGlMaps.mjs
var scaleModeToGlFilter = {
	linear: 9729,
	nearest: 9728
};
var mipmapScaleModeToGlFilter = {
	linear: {
		linear: 9987,
		nearest: 9985
	},
	nearest: {
		linear: 9986,
		nearest: 9984
	}
};
var wrapModeToGlAddress = {
	"clamp-to-edge": 33071,
	repeat: 10497,
	"mirror-repeat": 33648
};
var compareModeToGlCompare = {
	never: 512,
	less: 513,
	equal: 514,
	"less-equal": 515,
	greater: 516,
	"not-equal": 517,
	"greater-equal": 518,
	always: 519
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/utils/applyStyleParams.mjs
function applyStyleParams(style, gl, mipmaps, anisotropicExt, glFunctionName, firstParam, forceClamp, firstCreation) {
	const castParam = firstParam;
	if (!firstCreation || style.addressModeU !== "repeat" || style.addressModeV !== "repeat" || style.addressModeW !== "repeat") {
		const wrapModeS = wrapModeToGlAddress[forceClamp ? "clamp-to-edge" : style.addressModeU];
		const wrapModeT = wrapModeToGlAddress[forceClamp ? "clamp-to-edge" : style.addressModeV];
		const wrapModeR = wrapModeToGlAddress[forceClamp ? "clamp-to-edge" : style.addressModeW];
		gl[glFunctionName](castParam, gl.TEXTURE_WRAP_S, wrapModeS);
		gl[glFunctionName](castParam, gl.TEXTURE_WRAP_T, wrapModeT);
		if (gl.TEXTURE_WRAP_R) gl[glFunctionName](castParam, gl.TEXTURE_WRAP_R, wrapModeR);
	}
	if (!firstCreation || style.magFilter !== "linear") gl[glFunctionName](castParam, gl.TEXTURE_MAG_FILTER, scaleModeToGlFilter[style.magFilter]);
	if (mipmaps) {
		if (!firstCreation || style.mipmapFilter !== "linear") {
			const glFilterMode = mipmapScaleModeToGlFilter[style.minFilter][style.mipmapFilter];
			gl[glFunctionName](castParam, gl.TEXTURE_MIN_FILTER, glFilterMode);
		}
	} else gl[glFunctionName](castParam, gl.TEXTURE_MIN_FILTER, scaleModeToGlFilter[style.minFilter]);
	if (anisotropicExt && style.maxAnisotropy > 1) {
		const level = Math.min(style.maxAnisotropy, gl.getParameter(anisotropicExt.MAX_TEXTURE_MAX_ANISOTROPY_EXT));
		gl[glFunctionName](castParam, anisotropicExt.TEXTURE_MAX_ANISOTROPY_EXT, level);
	}
	if (style.compare) {
		gl[glFunctionName](castParam, gl.TEXTURE_COMPARE_FUNC, compareModeToGlCompare[style.compare]);
		gl[glFunctionName](castParam, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
	} else if (!firstCreation && gl.TEXTURE_COMPARE_MODE) gl[glFunctionName](castParam, gl.TEXTURE_COMPARE_MODE, gl.NONE);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/utils/mapFormatToGlFormat.mjs
function mapFormatToGlFormat(gl) {
	return {
		r8unorm: gl.RED,
		r8snorm: gl.RED,
		r8uint: gl.RED_INTEGER,
		r8sint: gl.RED_INTEGER,
		r16uint: gl.RED_INTEGER,
		r16sint: gl.RED_INTEGER,
		r16float: gl.RED,
		rg8unorm: gl.RG,
		rg8snorm: gl.RG,
		rg8uint: gl.RG_INTEGER,
		rg8sint: gl.RG_INTEGER,
		r32uint: gl.RED_INTEGER,
		r32sint: gl.RED_INTEGER,
		r32float: gl.RED,
		rg16uint: gl.RG_INTEGER,
		rg16sint: gl.RG_INTEGER,
		rg16float: gl.RG,
		rgba8unorm: gl.RGBA,
		"rgba8unorm-srgb": gl.RGBA,
		rgba8snorm: gl.RGBA,
		rgba8uint: gl.RGBA_INTEGER,
		rgba8sint: gl.RGBA_INTEGER,
		bgra8unorm: gl.RGBA,
		"bgra8unorm-srgb": gl.RGBA,
		rgb9e5ufloat: gl.RGB,
		rgb10a2unorm: gl.RGBA,
		rg11b10ufloat: gl.RGB,
		rg32uint: gl.RG_INTEGER,
		rg32sint: gl.RG_INTEGER,
		rg32float: gl.RG,
		rgba16uint: gl.RGBA_INTEGER,
		rgba16sint: gl.RGBA_INTEGER,
		rgba16float: gl.RGBA,
		rgba32uint: gl.RGBA_INTEGER,
		rgba32sint: gl.RGBA_INTEGER,
		rgba32float: gl.RGBA,
		stencil8: gl.STENCIL_INDEX8,
		depth16unorm: gl.DEPTH_COMPONENT,
		depth24plus: gl.DEPTH_COMPONENT,
		"depth24plus-stencil8": gl.DEPTH_STENCIL,
		depth32float: gl.DEPTH_COMPONENT,
		"depth32float-stencil8": gl.DEPTH_STENCIL
	};
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/utils/mapFormatToGlInternalFormat.mjs
function mapFormatToGlInternalFormat(gl, extensions) {
	let srgb = {};
	let bgra8unorm = gl.RGBA;
	if (!(gl instanceof DOMAdapter.get().getWebGLRenderingContext())) {
		srgb = {
			"rgba8unorm-srgb": gl.SRGB8_ALPHA8,
			"bgra8unorm-srgb": gl.SRGB8_ALPHA8
		};
		bgra8unorm = gl.RGBA8;
	} else if (extensions.srgb) srgb = {
		"rgba8unorm-srgb": extensions.srgb.SRGB8_ALPHA8_EXT,
		"bgra8unorm-srgb": extensions.srgb.SRGB8_ALPHA8_EXT
	};
	return {
		r8unorm: gl.R8,
		r8snorm: gl.R8_SNORM,
		r8uint: gl.R8UI,
		r8sint: gl.R8I,
		r16uint: gl.R16UI,
		r16sint: gl.R16I,
		r16float: gl.R16F,
		rg8unorm: gl.RG8,
		rg8snorm: gl.RG8_SNORM,
		rg8uint: gl.RG8UI,
		rg8sint: gl.RG8I,
		r32uint: gl.R32UI,
		r32sint: gl.R32I,
		r32float: gl.R32F,
		rg16uint: gl.RG16UI,
		rg16sint: gl.RG16I,
		rg16float: gl.RG16F,
		rgba8unorm: gl.RGBA,
		...srgb,
		rgba8snorm: gl.RGBA8_SNORM,
		rgba8uint: gl.RGBA8UI,
		rgba8sint: gl.RGBA8I,
		bgra8unorm,
		rgb9e5ufloat: gl.RGB9_E5,
		rgb10a2unorm: gl.RGB10_A2,
		rg11b10ufloat: gl.R11F_G11F_B10F,
		rg32uint: gl.RG32UI,
		rg32sint: gl.RG32I,
		rg32float: gl.RG32F,
		rgba16uint: gl.RGBA16UI,
		rgba16sint: gl.RGBA16I,
		rgba16float: gl.RGBA16F,
		rgba32uint: gl.RGBA32UI,
		rgba32sint: gl.RGBA32I,
		rgba32float: gl.RGBA32F,
		stencil8: gl.STENCIL_INDEX8,
		depth16unorm: gl.DEPTH_COMPONENT16,
		depth24plus: gl.DEPTH_COMPONENT24,
		"depth24plus-stencil8": gl.DEPTH24_STENCIL8,
		depth32float: gl.DEPTH_COMPONENT32F,
		"depth32float-stencil8": gl.DEPTH32F_STENCIL8,
		...extensions.s3tc ? {
			"bc1-rgba-unorm": extensions.s3tc.COMPRESSED_RGBA_S3TC_DXT1_EXT,
			"bc2-rgba-unorm": extensions.s3tc.COMPRESSED_RGBA_S3TC_DXT3_EXT,
			"bc3-rgba-unorm": extensions.s3tc.COMPRESSED_RGBA_S3TC_DXT5_EXT
		} : {},
		...extensions.s3tc_sRGB ? {
			"bc1-rgba-unorm-srgb": extensions.s3tc_sRGB.COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT,
			"bc2-rgba-unorm-srgb": extensions.s3tc_sRGB.COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT,
			"bc3-rgba-unorm-srgb": extensions.s3tc_sRGB.COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT
		} : {},
		...extensions.rgtc ? {
			"bc4-r-unorm": extensions.rgtc.COMPRESSED_RED_RGTC1_EXT,
			"bc4-r-snorm": extensions.rgtc.COMPRESSED_SIGNED_RED_RGTC1_EXT,
			"bc5-rg-unorm": extensions.rgtc.COMPRESSED_RED_GREEN_RGTC2_EXT,
			"bc5-rg-snorm": extensions.rgtc.COMPRESSED_SIGNED_RED_GREEN_RGTC2_EXT
		} : {},
		...extensions.bptc ? {
			"bc6h-rgb-float": extensions.bptc.COMPRESSED_RGB_BPTC_SIGNED_FLOAT_EXT,
			"bc6h-rgb-ufloat": extensions.bptc.COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_EXT,
			"bc7-rgba-unorm": extensions.bptc.COMPRESSED_RGBA_BPTC_UNORM_EXT,
			"bc7-rgba-unorm-srgb": extensions.bptc.COMPRESSED_SRGB_ALPHA_BPTC_UNORM_EXT
		} : {},
		...extensions.etc ? {
			"etc2-rgb8unorm": extensions.etc.COMPRESSED_RGB8_ETC2,
			"etc2-rgb8unorm-srgb": extensions.etc.COMPRESSED_SRGB8_ETC2,
			"etc2-rgb8a1unorm": extensions.etc.COMPRESSED_RGB8_PUNCHTHROUGH_ALPHA1_ETC2,
			"etc2-rgb8a1unorm-srgb": extensions.etc.COMPRESSED_SRGB8_PUNCHTHROUGH_ALPHA1_ETC2,
			"etc2-rgba8unorm": extensions.etc.COMPRESSED_RGBA8_ETC2_EAC,
			"etc2-rgba8unorm-srgb": extensions.etc.COMPRESSED_SRGB8_ALPHA8_ETC2_EAC,
			"eac-r11unorm": extensions.etc.COMPRESSED_R11_EAC,
			"eac-rg11unorm": extensions.etc.COMPRESSED_SIGNED_RG11_EAC
		} : {},
		...extensions.astc ? {
			"astc-4x4-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_4x4_KHR,
			"astc-4x4-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR,
			"astc-5x4-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_5x4_KHR,
			"astc-5x4-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_5x4_KHR,
			"astc-5x5-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_5x5_KHR,
			"astc-5x5-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_5x5_KHR,
			"astc-6x5-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_6x5_KHR,
			"astc-6x5-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_6x5_KHR,
			"astc-6x6-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_6x6_KHR,
			"astc-6x6-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR,
			"astc-8x5-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_8x5_KHR,
			"astc-8x5-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_8x5_KHR,
			"astc-8x6-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_8x6_KHR,
			"astc-8x6-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_8x6_KHR,
			"astc-8x8-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_8x8_KHR,
			"astc-8x8-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR,
			"astc-10x5-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_10x5_KHR,
			"astc-10x5-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_10x5_KHR,
			"astc-10x6-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_10x6_KHR,
			"astc-10x6-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_10x6_KHR,
			"astc-10x8-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_10x8_KHR,
			"astc-10x8-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_10x8_KHR,
			"astc-10x10-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_10x10_KHR,
			"astc-10x10-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR,
			"astc-12x10-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_12x10_KHR,
			"astc-12x10-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_12x10_KHR,
			"astc-12x12-unorm": extensions.astc.COMPRESSED_RGBA_ASTC_12x12_KHR,
			"astc-12x12-unorm-srgb": extensions.astc.COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR
		} : {}
	};
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/utils/mapFormatToGlType.mjs
function mapFormatToGlType(gl) {
	return {
		r8unorm: gl.UNSIGNED_BYTE,
		r8snorm: gl.BYTE,
		r8uint: gl.UNSIGNED_BYTE,
		r8sint: gl.BYTE,
		r16uint: gl.UNSIGNED_SHORT,
		r16sint: gl.SHORT,
		r16float: gl.HALF_FLOAT,
		rg8unorm: gl.UNSIGNED_BYTE,
		rg8snorm: gl.BYTE,
		rg8uint: gl.UNSIGNED_BYTE,
		rg8sint: gl.BYTE,
		r32uint: gl.UNSIGNED_INT,
		r32sint: gl.INT,
		r32float: gl.FLOAT,
		rg16uint: gl.UNSIGNED_SHORT,
		rg16sint: gl.SHORT,
		rg16float: gl.HALF_FLOAT,
		rgba8unorm: gl.UNSIGNED_BYTE,
		"rgba8unorm-srgb": gl.UNSIGNED_BYTE,
		rgba8snorm: gl.BYTE,
		rgba8uint: gl.UNSIGNED_BYTE,
		rgba8sint: gl.BYTE,
		bgra8unorm: gl.UNSIGNED_BYTE,
		"bgra8unorm-srgb": gl.UNSIGNED_BYTE,
		rgb9e5ufloat: gl.UNSIGNED_INT_5_9_9_9_REV,
		rgb10a2unorm: gl.UNSIGNED_INT_2_10_10_10_REV,
		rg11b10ufloat: gl.UNSIGNED_INT_10F_11F_11F_REV,
		rg32uint: gl.UNSIGNED_INT,
		rg32sint: gl.INT,
		rg32float: gl.FLOAT,
		rgba16uint: gl.UNSIGNED_SHORT,
		rgba16sint: gl.SHORT,
		rgba16float: gl.HALF_FLOAT,
		rgba32uint: gl.UNSIGNED_INT,
		rgba32sint: gl.INT,
		rgba32float: gl.FLOAT,
		stencil8: gl.UNSIGNED_BYTE,
		depth16unorm: gl.UNSIGNED_SHORT,
		depth24plus: gl.UNSIGNED_INT,
		"depth24plus-stencil8": gl.UNSIGNED_INT_24_8,
		depth32float: gl.FLOAT,
		"depth32float-stencil8": gl.FLOAT_32_UNSIGNED_INT_24_8_REV
	};
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/utils/mapViewDimensionToGlTarget.mjs
function mapViewDimensionToGlTarget(gl) {
	return {
		"2d": gl.TEXTURE_2D,
		cube: gl.TEXTURE_CUBE_MAP,
		"1d": null,
		"3d": gl?.TEXTURE_3D || null,
		"2d-array": gl?.TEXTURE_2D_ARRAY || null,
		"cube-array": gl?.TEXTURE_CUBE_MAP_ARRAY || null
	};
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/texture/GlTextureSystem.mjs
var BYTES_PER_PIXEL = 4;
var _GlTextureSystem = class _GlTextureSystem {
	constructor(renderer) {
		this._glSamplers = /* @__PURE__ */ Object.create(null);
		this._boundTextures = [];
		/** Bit `n` is set while unit `n` may hold an integer-format texture; `resetState` sets every unit. */
		this._integerUnits = 0;
		this._activeTextureLocation = -1;
		this._boundSamplers = /* @__PURE__ */ Object.create(null);
		this._premultiplyAlpha = false;
		this._useSeparateSamplers = false;
		this._renderer = renderer;
		this._managedTextures = new GCManagedHash({
			renderer,
			type: "resource",
			onUnload: this.onSourceUnload.bind(this),
			name: "glTexture"
		});
		const baseUploaders = {
			image: glUploadImageResource,
			buffer: glUploadBufferImageResource,
			video: glUploadVideoResource,
			compressed: glUploadCompressedTextureResource,
			..._GlTextureSystem.uploadExtensions
		};
		this._uploads = {
			...baseUploaders,
			cube: createGlUploadCubeTextureResource(baseUploaders)
		};
	}
	/**
	* @deprecated since 8.15.0
	*/
	get managedTextures() {
		return Object.values(this._managedTextures.items);
	}
	contextChange(gl) {
		this._gl = gl;
		if (!this._mapFormatToInternalFormat) {
			this._mapFormatToInternalFormat = mapFormatToGlInternalFormat(gl, this._renderer.context.extensions);
			this._mapFormatToType = mapFormatToGlType(gl);
			this._mapFormatToFormat = mapFormatToGlFormat(gl);
			this._mapViewDimensionToGlTarget = mapViewDimensionToGlTarget(gl);
		}
		this._managedTextures.removeAll(true);
		this._glSamplers = /* @__PURE__ */ Object.create(null);
		this._boundSamplers = /* @__PURE__ */ Object.create(null);
		this._premultiplyAlpha = false;
		for (let i = 0; i < 16; i++) this.bind(Texture.EMPTY, i);
	}
	/**
	* Initializes a texture source, if it has already been initialized nothing will happen.
	* @param source - The texture source to initialize.
	* @returns The initialized texture source.
	*/
	initSource(source) {
		this.bind(source);
	}
	bind(texture, location = 0) {
		const source = texture.source;
		if (texture) {
			this.bindSource(source, location);
			if (this._useSeparateSamplers) this._bindSampler(source.style, location);
		} else {
			this.bindSource(null, location);
			if (this._useSeparateSamplers) this._bindSampler(null, location);
		}
	}
	bindSource(source, location = 0) {
		const gl = this._gl;
		source._gcLastUsed = this._renderer.gc.now;
		if (this._boundTextures[location] !== source) {
			this._setBoundTexture(location, source);
			this._activateLocation(location);
			source || (source = Texture.EMPTY.source);
			const glTexture = this.getGlSource(source);
			gl.bindTexture(glTexture.target, glTexture.texture);
		}
	}
	/**
	* Binds the empty texture over every integer texture on unit `location` and above
	*
	* WebGL fails a draw when a float sampler's unit holds an integer texture, even if the shader
	* never samples it. Call this after binding a batch's textures when the shader declares more
	* samplers than the batch binds.
	* @param location - The first texture unit to check.
	*/
	unbindIntegerTextures(location) {
		if (location >= 32) return;
		let units = this._integerUnits >>> location << location;
		while (units) {
			const unit = 31 - Math.clz32(units);
			units &= ~(1 << unit);
			this.bind(Texture.EMPTY, unit);
		}
	}
	/**
	* Records the source bound to a unit, keeping `_integerUnits` in step. Every per-unit write to
	* `_boundTextures` goes through here so the two can't drift apart.
	*
	* A unit has a separate binding per target (2D, 2D array, cube), and the batch shaders sample
	* the 2D target, so only a 2D source changes the unit's bit. Anything else, including null,
	* leaves it as it was: a bit left set after the integer texture is gone only costs one extra
	* `bind(Texture.EMPTY)` in `unbindIntegerTextures`, while a cleared bit over an integer texture
	* fails the next batch.
	* @param location - The texture unit.
	* @param source - The source now bound there, or null.
	*/
	_setBoundTexture(location, source) {
		this._boundTextures[location] = source;
		if (location < 0 || location > 31) return;
		if (!source || source.viewDimension !== "2d") return;
		if (isIntegerFormat(source.format)) this._integerUnits |= 1 << location;
		else this._integerUnits &= ~(1 << location);
	}
	_bindSampler(style, location = 0) {
		const gl = this._gl;
		if (!style) {
			this._boundSamplers[location] = null;
			gl.bindSampler(location, null);
			return;
		}
		const sampler = this._getGlSampler(style);
		if (this._boundSamplers[location] !== sampler) {
			this._boundSamplers[location] = sampler;
			gl.bindSampler(location, sampler);
		}
	}
	unbind(texture) {
		const source = texture.source;
		const boundTextures = this._boundTextures;
		const gl = this._gl;
		for (let i = 0; i < boundTextures.length; i++) if (boundTextures[i] === source) {
			this._activateLocation(i);
			const glTexture = this.getGlSource(source);
			gl.bindTexture(glTexture.target, null);
			this._setBoundTexture(i, null);
		}
	}
	_activateLocation(location) {
		if (this._activeTextureLocation !== location) {
			this._activeTextureLocation = location;
			this._gl.activeTexture(this._gl.TEXTURE0 + location);
		}
	}
	_initSource(source) {
		const gl = this._gl;
		const glTexture = new GlTexture(gl.createTexture());
		glTexture.type = this._mapFormatToType[source.format];
		glTexture.internalFormat = this._mapFormatToInternalFormat[source.format];
		glTexture.format = this._mapFormatToFormat[source.format];
		glTexture.target = this._mapViewDimensionToGlTarget[source.viewDimension];
		if (glTexture.target === null) throw new Error(`Unsupported view dimension: ${source.viewDimension} with this webgl version: ${this._renderer.context.webGLVersion}`);
		if (source.autoGenerateMipmaps && (this._renderer.context.supports.nonPowOf2mipmaps || source.isPowerOfTwo)) {
			const biggestDimension = Math.max(source.width, source.height, source.depth);
			source.mipLevelCount = Math.floor(Math.log2(biggestDimension)) + 1;
		}
		source._gpuData[this._renderer.uid] = glTexture;
		if (this._managedTextures.add(source)) {
			source.on("update", this.onSourceUpdate, this);
			source.on("resize", this.onSourceUpdate, this);
			source.on("styleChange", this.onStyleChange, this);
			source.on("updateMipmaps", this.onUpdateMipmaps, this);
		}
		this.onSourceUpdate(source);
		this.updateStyle(source, false);
		return glTexture;
	}
	onStyleChange(source) {
		this.updateStyle(source, false);
	}
	updateStyle(source, firstCreation) {
		const gl = this._gl;
		const glTexture = this.getGlSource(source);
		gl.bindTexture(glTexture.target, glTexture.texture);
		this._setBoundTexture(this._activeTextureLocation, source);
		applyStyleParams(source.style, gl, source.mipLevelCount > 1, this._renderer.context.extensions.anisotropicFiltering, "texParameteri", glTexture.target, !this._renderer.context.supports.nonPowOf2wrapping && !source.isPowerOfTwo, firstCreation);
	}
	onSourceUnload(source, contextLost = false) {
		const glTexture = source._gpuData[this._renderer.uid];
		if (!glTexture) return;
		if (!contextLost) {
			this.unbind(source);
			this._gl.deleteTexture(glTexture.texture);
			if (glTexture.msaaRenderBuffer) this._gl.deleteRenderbuffer(glTexture.msaaRenderBuffer);
		}
		source.off("update", this.onSourceUpdate, this);
		source.off("resize", this.onSourceUpdate, this);
		source.off("styleChange", this.onStyleChange, this);
		source.off("updateMipmaps", this.onUpdateMipmaps, this);
	}
	onSourceUpdate(source) {
		const gl = this._gl;
		const glTexture = this.getGlSource(source);
		gl.bindTexture(glTexture.target, glTexture.texture);
		this._setBoundTexture(this._activeTextureLocation, source);
		const premultipliedAlpha = source.alphaMode === "premultiply-alpha-on-upload" && !isIntegerFormat(source.format) && glTexture.target !== gl.TEXTURE_3D && glTexture.target !== gl.TEXTURE_2D_ARRAY;
		if (this._premultiplyAlpha !== premultipliedAlpha) {
			this._premultiplyAlpha = premultipliedAlpha;
			gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, premultipliedAlpha);
		}
		if (this._uploads[source.uploadMethodId]) this._uploads[source.uploadMethodId].upload(source, glTexture, gl, this._renderer.context.webGLVersion);
		else if (glTexture.target === gl.TEXTURE_2D) this._initEmptyTexture2D(glTexture, source);
		else if (glTexture.target === gl.TEXTURE_2D_ARRAY || glTexture.target === gl.TEXTURE_3D) this._initEmptyTexture3D(glTexture, source);
		else if (glTexture.target === gl.TEXTURE_CUBE_MAP) this._initEmptyTextureCube(glTexture, source);
		else throw new Error("[GlTextureSystem] Unsupported texture target for empty allocation.");
		this._applyMipRange(glTexture, source);
		if (source.autoGenerateMipmaps && source.mipLevelCount > 1) this.onUpdateMipmaps(source, false);
	}
	onUpdateMipmaps(source, bind = true) {
		if (bind) this.bindSource(source, 0);
		const glTexture = this.getGlSource(source);
		this._gl.generateMipmap(glTexture.target);
	}
	_initEmptyTexture2D(glTexture, source) {
		const gl = this._gl;
		gl.texImage2D(gl.TEXTURE_2D, 0, glTexture.internalFormat, source.pixelWidth, source.pixelHeight, 0, glTexture.format, glTexture.type, null);
		let w = Math.max(source.pixelWidth >> 1, 1);
		let h = Math.max(source.pixelHeight >> 1, 1);
		for (let level = 1; level < source.mipLevelCount; level++) {
			gl.texImage2D(gl.TEXTURE_2D, level, glTexture.internalFormat, w, h, 0, glTexture.format, glTexture.type, null);
			w = Math.max(w >> 1, 1);
			h = Math.max(h >> 1, 1);
		}
	}
	/**
	* Allocates a texture with a depth: the layers of a 2D array or the slices of a 3D texture.
	* Layer counts stay the same at every mip level; 3D depth halves like width and height.
	* @param glTexture - The GL texture wrapper.
	* @param source - The texture source describing the size.
	*/
	_initEmptyTexture3D(glTexture, source) {
		const gl = this._gl;
		const is3D = glTexture.target === gl.TEXTURE_3D;
		let w = source.pixelWidth;
		let h = source.pixelHeight;
		let d = source.depthOrArrayLayers;
		for (let level = 0; level < source.mipLevelCount; level++) {
			gl.texImage3D(glTexture.target, level, glTexture.internalFormat, w, h, d, 0, glTexture.format, glTexture.type, null);
			w = Math.max(w >> 1, 1);
			h = Math.max(h >> 1, 1);
			if (is3D) d = Math.max(d >> 1, 1);
		}
	}
	_initEmptyTextureCube(glTexture, source) {
		const gl = this._gl;
		const totalCubeFaces = 6;
		for (let face = 0; face < totalCubeFaces; face++) gl.texImage2D(gl.TEXTURE_CUBE_MAP_POSITIVE_X + face, 0, glTexture.internalFormat, source.pixelWidth, source.pixelHeight, 0, glTexture.format, glTexture.type, null);
		let w = Math.max(source.pixelWidth >> 1, 1);
		let h = Math.max(source.pixelHeight >> 1, 1);
		for (let level = 1; level < source.mipLevelCount; level++) {
			for (let face = 0; face < totalCubeFaces; face++) gl.texImage2D(gl.TEXTURE_CUBE_MAP_POSITIVE_X + face, level, glTexture.internalFormat, w, h, 0, glTexture.format, glTexture.type, null);
			w = Math.max(w >> 1, 1);
			h = Math.max(h >> 1, 1);
		}
	}
	/**
	* Applies a mip range to the currently-bound texture so WebGL2 considers the texture "mipmap complete"
	* for the declared `mipLevelCount` (especially important for partial mip chains rendered via FBO).
	* @param glTexture - The GL texture wrapper.
	* @param source - The texture source describing mipLevelCount.
	*/
	_applyMipRange(glTexture, source) {
		if (this._renderer.context.webGLVersion !== 2) return;
		if (source.mipLevelCount <= 1) return;
		const gl = this._gl;
		const maxLevel = Math.max((source.mipLevelCount | 0) - 1, 0);
		gl.texParameteri(glTexture.target, gl.TEXTURE_BASE_LEVEL, 0);
		gl.texParameteri(glTexture.target, gl.TEXTURE_MAX_LEVEL, maxLevel);
	}
	_initSampler(style) {
		const gl = this._gl;
		const glSampler = this._gl.createSampler();
		this._glSamplers[style._resourceId] = glSampler;
		applyStyleParams(style, gl, this._boundTextures[this._activeTextureLocation].mipLevelCount > 1, this._renderer.context.extensions.anisotropicFiltering, "samplerParameteri", glSampler, false, true);
		return this._glSamplers[style._resourceId];
	}
	_getGlSampler(sampler) {
		return this._glSamplers[sampler._resourceId] || this._initSampler(sampler);
	}
	getGlSource(source) {
		source._gcLastUsed = this._renderer.gc.now;
		return source._gpuData[this._renderer.uid] || this._initSource(source);
	}
	/**
	* The multisampled renderbuffer an antialiased texture is drawn into, made on first use, with its storage
	* at the texture's current size. It belongs to the texture, so every render target over the texture shares
	* its samples, and it is deleted with the texture's GL texture.
	* @param source - a colour attachment of an antialiased target, or its depth/stencil texture
	* @returns its multisampled renderbuffer
	*/
	getMsaaRenderBuffer(source) {
		const gl = this._gl;
		const glTexture = this.getGlSource(source);
		glTexture.msaaRenderBuffer ?? (glTexture.msaaRenderBuffer = gl.createRenderbuffer());
		if (glTexture.msaaWidth !== source.pixelWidth || glTexture.msaaHeight !== source.pixelHeight) {
			glTexture.msaaWidth = source.pixelWidth;
			glTexture.msaaHeight = source.pixelHeight;
			gl.bindRenderbuffer(gl.RENDERBUFFER, glTexture.msaaRenderBuffer);
			gl.renderbufferStorageMultisample(gl.RENDERBUFFER, 4, glTexture.internalFormat, source.pixelWidth, source.pixelHeight);
		}
		return glTexture.msaaRenderBuffer;
	}
	generateCanvas(texture) {
		const { pixels, width, height } = this.getPixels(texture);
		const canvas = DOMAdapter.get().createCanvas();
		canvas.width = width;
		canvas.height = height;
		const ctx = canvas.getContext("2d");
		if (ctx) {
			const imageData = ctx.createImageData(width, height);
			imageData.data.set(pixels);
			ctx.putImageData(imageData, 0, 0);
		}
		return canvas;
	}
	getPixels(texture) {
		const resolution = texture.source.resolution;
		const frame = texture.frame;
		const width = Math.max(Math.round(frame.width * resolution), 1);
		const height = Math.max(Math.round(frame.height * resolution), 1);
		const pixels = new Uint8Array(BYTES_PER_PIXEL * width * height);
		const renderer = this._renderer;
		const renderTarget = renderer.renderTarget.getRenderTarget(texture);
		const glRenterTarget = renderer.renderTarget.getGpuRenderTarget(renderTarget);
		const gl = renderer.gl;
		renderer.renderTarget.adaptor.bindFramebuffer(glRenterTarget.resolveTargetFramebuffer);
		gl.readPixels(Math.round(frame.x * resolution), Math.round(frame.y * resolution), width, height, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
		return {
			pixels: new Uint8ClampedArray(pixels.buffer),
			width,
			height
		};
	}
	destroy() {
		this._managedTextures.destroy();
		this._glSamplers = null;
		this._boundTextures = null;
		this._boundSamplers = null;
		this._mapFormatToInternalFormat = null;
		this._mapFormatToType = null;
		this._mapFormatToFormat = null;
		this._uploads = null;
		this._renderer = null;
	}
	resetState() {
		const maxTextures = this._renderer.limits.maxTextures;
		this._activeTextureLocation = -1;
		this._boundTextures.fill(null);
		this._integerUnits = maxTextures >= 32 ? -1 : (1 << maxTextures) - 1;
		this._boundSamplers = /* @__PURE__ */ Object.create(null);
		const gl = this._gl;
		this._premultiplyAlpha = false;
		gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, this._premultiplyAlpha);
	}
};
/** @ignore */
_GlTextureSystem.extension = {
	type: [ExtensionType.WebGLSystem],
	name: "texture"
};
/**
* Optional uploaders registered via {@link ExtensionType.TextureUploaderWebGL}. Each entry is
* merged into {@link _uploads} at construction time, so import order matters: register the
* extension before creating the renderer.
* @internal
*/
_GlTextureSystem.uploadExtensions = /* @__PURE__ */ Object.create(null);
var GlTextureSystem = _GlTextureSystem;
extensions.handleByMap(ExtensionType.TextureUploaderWebGL, GlTextureSystem.uploadExtensions);
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/gl/AbstractGlGraphicsAdaptor.mjs
var AbstractGlGraphicsAdaptor = class {
	/**
	* Returns the shader used when the context has no custom shader.
	* @param _renderData - The render data of the context
	*/
	_getShader(_renderData) {
		return this.shader;
	}
	execute(graphicsPipe, renderable) {
		const context = renderable.context;
		const renderer = graphicsPipe.renderer;
		const renderData = this._getRenderData(renderer, context);
		const { batcher, instructions } = renderData;
		const shader = context.customShader || this._getShader(renderData);
		shader.groups[0] = renderer.globalUniforms.bindGroup;
		renderer.state.set(graphicsPipe.state);
		renderer.shader.bind(shader);
		renderer.geometry.bind(batcher.geometry, shader.glProgram);
		const batches = instructions.instructions;
		for (let i = 0; i < instructions.instructionSize; i++) {
			const batch = batches[i];
			if (batch.size) {
				for (let j = 0; j < batch.textures.count; j++) renderer.texture.bind(batch.textures.textures[j], j);
				renderer.texture.unbindIntegerTextures(batch.textures.count);
				renderer.geometry.draw(batch.topology, batch.size, batch.start);
			}
		}
	}
	destroy() {
		this.shader.destroy(true);
		this.shader = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/gl/GlGraphicsAdaptor.mjs
var GlGraphicsAdaptor = class extends AbstractGlGraphicsAdaptor {
	contextChange(renderer) {
		const uniforms = new UniformGroup({
			uColor: {
				value: new Float32Array([
					1,
					1,
					1,
					1
				]),
				type: "vec4<f32>"
			},
			uTransformMatrix: {
				value: new Matrix(),
				type: "mat3x3<f32>"
			},
			uRound: {
				value: 0,
				type: "f32"
			}
		});
		const maxTextures = renderer.limits.maxBatchableTextures;
		const glProgram = compileHighShaderGlProgram({
			name: "graphics",
			bits: [
				colorBitGl,
				generateTextureBatchBitGl(maxTextures),
				localUniformBitGl,
				roundPixelsBitGl
			]
		});
		this.shader = new Shader({
			glProgram,
			resources: {
				localUniforms: uniforms,
				batchSamplers: getBatchSamplersUniformGroup(maxTextures)
			}
		});
	}
	_getRenderData(renderer, context) {
		return renderer.graphicsContext.getContextRenderData(context);
	}
};
/** @ignore */
GlGraphicsAdaptor.extension = {
	type: [ExtensionType.WebGLPipesAdaptor],
	name: "graphics"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/mesh/gl/GlMeshAdaptor.mjs
var GlMeshAdaptor = class {
	init() {
		const glProgram = compileHighShaderGlProgram({
			name: "mesh",
			bits: [
				localUniformBitGl,
				textureBitGl,
				roundPixelsBitGl
			]
		});
		this._shader = new Shader({
			glProgram,
			resources: {
				uTexture: Texture.EMPTY.source,
				textureUniforms: { uTextureMatrix: {
					type: "mat3x3<f32>",
					value: new Matrix()
				} }
			}
		});
	}
	execute(meshPipe, mesh) {
		const renderer = meshPipe.renderer;
		let shader = mesh._shader;
		if (!shader) {
			shader = this._shader;
			const texture = mesh.texture;
			const source = texture.source;
			shader.resources.uTexture = source;
			shader.resources.uSampler = source.style;
			shader.resources.textureUniforms.uniforms.uTextureMatrix = texture.textureMatrix.mapCoord;
		} else if (!shader.glProgram) {
			warn("Mesh shader has no glProgram", mesh.shader);
			return;
		}
		shader.groups[100] = renderer.globalUniforms.bindGroup;
		shader.groups[101] = meshPipe.localUniformsBindGroup;
		renderer.encoder.draw({
			geometry: mesh._geometry,
			shader,
			state: mesh.state
		});
	}
	destroy() {
		this._shader.destroy(true);
		this._shader = null;
	}
};
GlMeshAdaptor.extension = {
	type: [ExtensionType.WebGLPipesAdaptor],
	name: "mesh"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gl/WebGLRenderer.mjs
var WebGLRenderer_exports = /* @__PURE__ */ __exportAll({ WebGLRenderer: () => WebGLRenderer });
var DefaultWebGLSystems = [
	...SharedSystems,
	GlUboSystem,
	GlBackBufferSystem,
	GlContextSystem,
	GlLimitsSystem,
	GlBufferSystem,
	GlTextureSystem,
	GlRenderTargetSystem,
	GlGeometrySystem,
	GlUniformGroupSystem,
	GlShaderSystem,
	GlEncoderSystem,
	GlStateSystem,
	GlStencilSystem,
	GlColorMaskSystem
];
var DefaultWebGLPipes = [...SharedRenderPipes];
var DefaultWebGLAdapters = [
	GlBatchAdaptor,
	GlMeshAdaptor,
	GlGraphicsAdaptor
];
var systems$1 = [];
var renderPipes$1 = [];
var renderPipeAdaptors$1 = [];
var loaders$1 = [];
extensions.handleByNamedList(ExtensionType.WebGLSystem, systems$1);
extensions.handleByNamedList(ExtensionType.WebGLPipes, renderPipes$1);
extensions.handleByNamedList(ExtensionType.WebGLPipesAdaptor, renderPipeAdaptors$1);
extensions.handleByNamedList(ExtensionType.WebGLLoader, loaders$1);
extensions.add(...DefaultWebGLSystems, ...DefaultWebGLPipes, ...DefaultWebGLAdapters);
var WebGLRenderer = class extends AbstractRenderer {
	constructor() {
		const systemConfig = {
			name: "webgl",
			type: RendererType.WEBGL,
			systems: systems$1,
			renderPipes: renderPipes$1,
			renderPipeAdaptors: renderPipeAdaptors$1,
			loaders: loaders$1
		};
		super(systemConfig);
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/BindGroupSystem.mjs
var nextCacheId = 0;
var GpuBindGroupEntry = class {
	constructor(gpuBindGroup, now, keyLow, keyHigh, layoutKey, cacheId) {
		this.autoGarbageCollect = true;
		/** Part of the {@link GCable} contract; a cached bind group owns no per-renderer GPU data. */
		this._gpuData = null;
		this.gpuBindGroup = gpuBindGroup;
		this._gcLastUsed = now;
		this.keyLow = keyLow;
		this.keyHigh = keyHigh;
		this.layoutKey = layoutKey;
		this.cacheId = cacheId;
	}
	/**
	* Native bind groups have no destroy; dropping the reference is the whole release. Anything
	* still holding the group (a recorded render bundle, a graphics batch) keeps it alive, and the
	* next immediate-mode bind simply recreates the cache entry.
	*/
	unload() {
		this.gpuBindGroup = null;
	}
};
var BindGroupSystem = class {
	constructor(renderer) {
		/**
		* The cached native bind groups, one per slot. A slot is 30 bits of the content and layout keys,
		* which keeps it a small integer; the entry holds the whole of both keys and a hit compares them.
		* Two different keys that land on one slot replace each other.
		*/
		this._hash = /* @__PURE__ */ Object.create(null);
		this._cacheId = 0;
		this._renderer = renderer;
		renderer.gc.addResourceHash(this, "_hash", "resource");
		renderer.gc.addCollection(this, "_hash", "hash");
	}
	contextChange(gpu) {
		this._gpu = gpu;
		this._cacheId = ++nextCacheId;
		this._hash = /* @__PURE__ */ Object.create(null);
	}
	getBindGroup(bindGroup, program, groupIndex) {
		const layoutKey = program._layoutKey << 4 | groupIndex;
		let entry = bindGroup._gpuEntry;
		if (entry !== null && bindGroup._gpuEntryLayoutKey === layoutKey && entry.gpuBindGroup !== null && entry.cacheId === this._cacheId) {
			entry._gcLastUsed = this._renderer.gc.now;
			return entry.gpuBindGroup;
		}
		const keyLow = bindGroup._keyLow;
		const keyHigh = bindGroup._keyHigh;
		const slot = (keyLow ^ Math.imul(layoutKey + 1, 2654435761)) & 1073741823;
		entry = this._hash[slot];
		if (entry && entry.keyLow === keyLow && entry.keyHigh === keyHigh && entry.layoutKey === layoutKey) entry._gcLastUsed = this._renderer.gc.now;
		else {
			entry = new GpuBindGroupEntry(this._createBindGroup(bindGroup, program, groupIndex), this._renderer.gc.now, keyLow, keyHigh, layoutKey, this._cacheId);
			this._hash[slot] = entry;
		}
		bindGroup._gpuEntry = entry;
		bindGroup._gpuEntryLayoutKey = layoutKey;
		return entry.gpuBindGroup;
	}
	_createBindGroup(group, program, groupIndex) {
		const device = this._gpu.device;
		const programLayout = program.layout[groupIndex];
		const groupLayout = group.layout;
		const entries = [];
		const renderer = this._renderer;
		for (const j in programLayout) {
			const resource = group.resources[groupLayout ? groupLayout[j] : programLayout[j]];
			if (!resource || resource.destroyed) throw new Error(`[BindGroup] no usable resource for the shader's '${j}' binding: it was never set, was destroyed while a shader still uses it, or is missing from the bind group's layout.`);
			let gpuResource;
			if (resource._resourceType === "uniformGroup") {
				const uniformGroup = resource;
				renderer.ubo.updateUniformGroup(uniformGroup);
				const buffer = uniformGroup.buffer;
				gpuResource = {
					buffer: renderer.buffer.getGPUBuffer(buffer),
					offset: 0,
					size: buffer.descriptor.size
				};
			} else if (resource._resourceType === "buffer") {
				const buffer = resource;
				gpuResource = {
					buffer: renderer.buffer.getGPUBuffer(buffer),
					offset: 0,
					size: buffer.descriptor.size
				};
			} else if (resource._resourceType === "bufferResource") {
				const bufferResource = resource;
				gpuResource = {
					buffer: renderer.buffer.getGPUBuffer(bufferResource.buffer),
					offset: bufferResource.offset,
					size: bufferResource.size
				};
			} else if (resource._resourceType === "textureSampler") {
				const sampler = resource;
				gpuResource = renderer.texture.getGpuSampler(sampler);
			} else if (resource._resourceType === "textureSource") {
				const texture = resource;
				gpuResource = renderer.texture.getTextureView(texture);
			} else if (resource._resourceType === "textureView") {
				const textureView = resource;
				gpuResource = renderer.texture.getTextureView(textureView.source, textureView.viewDescriptor);
			}
			entries.push({
				binding: programLayout[j],
				resource: gpuResource
			});
		}
		const layout = renderer.shader.getProgramData(program).bindGroups[groupIndex];
		return device.createBindGroup({
			layout,
			entries
		});
	}
	destroy() {
		this._hash = null;
		this._renderer = null;
	}
};
/** @ignore */
BindGroupSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "bindGroup"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/buffer/GpuBufferSystem.mjs
var GpuBufferData = class {
	constructor(gpuBuffer) {
		this.gpuBuffer = gpuBuffer;
	}
	destroy() {
		this.gpuBuffer.destroy();
		this.gpuBuffer = null;
	}
};
var GpuBufferSystem = class {
	constructor(renderer) {
		this._renderer = renderer;
		this._managedBuffers = new GCManagedHash({
			renderer,
			type: "resource",
			onUnload: this.onBufferUnload.bind(this),
			name: "gpuBuffer"
		});
	}
	contextChange(gpu) {
		this._gpu = gpu;
		this.destroyAll();
	}
	getGPUBuffer(buffer) {
		buffer._gcLastUsed = this._renderer.gc.now;
		return buffer._gpuData[this._renderer.uid]?.gpuBuffer || this.createGPUBuffer(buffer);
	}
	updateBuffer(buffer) {
		const gpuBuffer = this.getGPUBuffer(buffer);
		const data = buffer.data;
		if (buffer._updateID && data) {
			buffer._updateID = 0;
			this._gpu.device.queue.writeBuffer(gpuBuffer, buffer._updateOffset, data.buffer, data.byteOffset + buffer._updateOffset, (buffer._updateSize || data.byteLength) + 3 & -4);
		}
		return gpuBuffer;
	}
	/** dispose all WebGL resources of all managed buffers */
	destroyAll() {
		this._managedBuffers.removeAll();
	}
	onBufferUnload(buffer) {
		buffer.off("update", this.updateBuffer, this);
		buffer.off("change", this.onBufferChange, this);
	}
	createGPUBuffer(buffer) {
		const gpuBuffer = this._gpu.device.createBuffer(buffer.descriptor);
		buffer._updateID = 0;
		if (buffer.data) {
			fastCopy(buffer.data.buffer, gpuBuffer.getMappedRange(), buffer.data.byteOffset, buffer.data.byteLength);
			gpuBuffer.unmap();
		}
		buffer._gpuData[this._renderer.uid] = new GpuBufferData(gpuBuffer);
		if (this._managedBuffers.add(buffer)) {
			buffer.on("update", this.updateBuffer, this);
			buffer.on("change", this.onBufferChange, this);
		}
		return gpuBuffer;
	}
	onBufferChange(buffer) {
		this._managedBuffers.remove(buffer);
		buffer._updateID = 0;
		this.createGPUBuffer(buffer);
	}
	destroy() {
		this._managedBuffers.destroy();
		this._renderer = null;
		this._gpu = null;
	}
};
/** @ignore */
GpuBufferSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "buffer"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/buffer/UboBatch.mjs
var UboBatch = class {
	constructor({ minUniformOffsetAlignment }) {
		this._minUniformOffsetAlignment = 256;
		this.byteIndex = 0;
		this._minUniformOffsetAlignment = minUniformOffsetAlignment;
		this.data = /* @__PURE__ */ new Float32Array(65535);
	}
	clear() {
		this.byteIndex = 0;
	}
	addEmptyGroup(size) {
		if (size > this._minUniformOffsetAlignment / 4) throw new Error(`UniformBufferBatch: array is too large: ${size * 4}`);
		const start = this.byteIndex;
		let newSize = start + size * 4;
		newSize = Math.ceil(newSize / this._minUniformOffsetAlignment) * this._minUniformOffsetAlignment;
		if (newSize > this.data.length * 4) throw new Error("UniformBufferBatch: ubo batch got too big");
		this.byteIndex = newSize;
		return start;
	}
	addGroup(array) {
		const offset = this.addEmptyGroup(array.length);
		for (let i = 0; i < array.length; i++) this.data[offset / 4 + i] = array[i];
		return offset;
	}
	destroy() {
		this.data = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/GpuColorMaskSystem.mjs
var GpuColorMaskSystem = class {
	constructor(renderer) {
		this._colorMaskCache = 15;
		this._renderer = renderer;
	}
	setMask(colorMask) {
		if (this._colorMaskCache === colorMask) return;
		this._colorMaskCache = colorMask;
		this._renderer.pipeline.setColorMask(colorMask);
	}
	destroy() {
		this._renderer = null;
		this._colorMaskCache = null;
	}
};
/** @ignore */
GpuColorMaskSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "colorMask"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/utils/browser/isWebKit.mjs
function isWebKit(range) {
	const { userAgent } = DOMAdapter.get().getNavigator();
	if (!/AppleWebKit\//.test(userAgent) || /Chrome\/|Chromium\//.test(userAgent)) return false;
	if (!range) return true;
	const version = /Version\/([\d.]+)/.exec(userAgent)?.[1];
	if (!version) return true;
	if (range.from && compareVersions(version, range.from) < 0) return false;
	if (range.before && compareVersions(version, range.before) >= 0) return false;
	return true;
}
function compareVersions(a, b) {
	const pa = a.split(".");
	const pb = b.split(".");
	for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
		const diff = (parseInt(pa[i], 10) || 0) - (parseInt(pb[i], 10) || 0);
		if (diff) return diff;
	}
	return 0;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/GpuDeviceSystem.mjs
var tileBasedVendors = /* @__PURE__ */ new Set([
	"apple",
	"arm",
	"qualcomm",
	"img-tec"
]);
var GpuDeviceSystem = class {
	/**
	* @param {WebGPURenderer} renderer - The renderer this System works for.
	*/
	constructor(renderer) {
		this._renderer = renderer;
	}
	async init(options) {
		if (this._initPromise) return this._initPromise;
		this._options = options;
		this._initPromise = (options.gpu ? Promise.resolve(options.gpu) : this._createDeviceAndAdaptor(options)).then((gpu) => this._setGpu(gpu));
		return this._initPromise;
	}
	_setGpu(gpu) {
		this.gpu = gpu;
		this.extensions = {
			transientAttachment: typeof GPUTextureUsage.TRANSIENT_ATTACHMENT === "number" && !isWebKit({
				from: "27.1",
				before: "28"
			}),
			tileBased: tileBasedVendors.has(gpu.adapter?.info?.vendor)
		};
		if (!this._options.gpu) gpu.device.lost.then(() => this._restoreDevice()).catch((e) => warn("WebGPU device was lost and could not be restored", e));
		this._renderer.runners.contextChange.emit(this.gpu);
	}
	async _restoreDevice() {
		if (!this._renderer) return;
		const gpu = await this._createDeviceAndAdaptor(this._options);
		if (!this._renderer) {
			gpu.device.destroy();
			return;
		}
		this._setGpu(gpu);
	}
	/**
	* Handle the context change event
	* @param gpu
	*/
	contextChange(gpu) {
		this._renderer.gpu = gpu;
	}
	/**
	* Helper class to create a WebGL Context
	* @param {object} options - An options object that gets passed in to the canvas element containing the
	*    context attributes
	* @see https://developer.mozilla.org/en/docs/Web/API/HTMLCanvasElement/getContext
	* @returns {WebGLRenderingContext} the WebGL context
	*/
	async _createDeviceAndAdaptor(options) {
		const adapter = await DOMAdapter.get().getNavigator().gpu.requestAdapter({
			powerPreference: options.powerPreference,
			forceFallbackAdapter: options.forceFallbackAdapter
		});
		if (!adapter) throw new Error("WebGPU not supported. No GPU adapter was returned by navigator.gpu.requestAdapter().");
		const requiredFeatures = [
			"texture-compression-bc",
			"texture-compression-astc",
			"texture-compression-etc2",
			"indirect-first-instance",
			"bgra8unorm-storage",
			"texture-formats-tier1"
		].filter((feature) => adapter.features.has(feature));
		return {
			adapter,
			device: await adapter.requestDevice({
				requiredFeatures,
				requiredLimits: {
					maxSampledTexturesPerShaderStage: adapter.limits.maxSampledTexturesPerShaderStage,
					maxSamplersPerShaderStage: adapter.limits.maxSamplersPerShaderStage,
					minUniformBufferOffsetAlignment: adapter.limits.minUniformBufferOffsetAlignment
				}
			})
		};
	}
	destroy() {
		if (!this._options?.gpu) this.gpu?.device.destroy();
		this.gpu = null;
		this.extensions = null;
		this._renderer = null;
	}
};
/** @ignore */
GpuDeviceSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "device"
};
/** The default options for the GpuDeviceSystem. */
GpuDeviceSystem.defaultOptions = {
	/**
	* {@link WebGPUOptions.powerPreference}
	* @default default
	*/
	powerPreference: void 0,
	/**
	* Force the use of the fallback adapter
	* @default false
	*/
	forceFallbackAdapter: false
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/RenderBundle.mjs
var RenderBundle = class {
	/**
	* @param gpuBundle - The recorded native render bundle.
	* @param stateKey - The pipeline state key captured when recording began.
	* @param device - The device the bundle was recorded on.
	* @param label - Optional debug label for the bundle.
	*/
	constructor(gpuBundle, stateKey, device, label) {
		this.gpuBundle = gpuBundle;
		this.stateKey = stateKey;
		this.device = device;
		this.label = label;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/GpuEncoderSystem.mjs
var GpuEncoderSystem = class {
	constructor(renderer) {
		/**
		* Per-slot cache of the last (bindGroup, program, cache entry) bound to that
		* group index. All three prongs must match for the encoder to skip rebinding —
		* see {@link setBindGroup}. Slots are allocated once in the constructor and
		* mutated in place to avoid per-call allocation on the hot path.
		*/
		this._boundBindGroup = /* @__PURE__ */ Object.create(null);
		this._boundVertexBuffer = /* @__PURE__ */ Object.create(null);
		this._renderer = renderer;
		for (let i = 0; i < 16; i++) this._boundBindGroup[i] = {
			bindGroup: null,
			program: null,
			entry: null
		};
	}
	renderStart() {
		this.commandFinished = new Promise((resolve) => {
			this._resolveCommandFinished = resolve;
		});
		this.commandEncoder = this._renderer.gpu.device.createCommandEncoder();
	}
	/**
	* Ends any open pass and begins one on the target's descriptor.
	* @param gpuRenderTarget - the target to render to
	* @returns the begun pass
	*/
	beginRenderPass(gpuRenderTarget) {
		this.endRenderPass();
		this._clearCache();
		this._passEncoder = this.commandEncoder.beginRenderPass(gpuRenderTarget.descriptor);
		this.renderPassEncoder = this._passEncoder;
		return this._passEncoder;
	}
	endRenderPass() {
		if (this._passEncoder) this._passEncoder.end();
		this.renderPassEncoder = null;
		this._passEncoder = null;
	}
	/**
	* Begins recording a render bundle. While recording, all draw commands are captured into a
	* {@link GPURenderBundleEncoder} instead of the active render pass. The current render pass
	* encoder is saved and restored when {@link endBundle} is called.
	*
	* Render bundles allow pre-recording of draw commands that can be replayed multiple times
	* via {@link executeBundle}, reducing CPU overhead for repeated draw sequences.
	* @param label - Optional debug label. Names the bundle in GPU captures and in the WebGPU
	* validation errors it can raise when replayed, instead of `(unlabeled)`.
	* @throws If a render bundle is already being recorded.
	*/
	beginBundle(label) {
		if (this._passEncoder !== this.renderPassEncoder) throw new Error("Cannot begin a new render bundle while one is already being recorded.");
		this._clearCache();
		const pipeline = this._renderer.pipeline;
		const descriptor = pipeline.getBundleDescriptor();
		descriptor.label = label;
		this._bundleStateKey = pipeline.bundleStateKey;
		this._bundleLabel = label;
		this.renderPassEncoder = this._gpu.device.createRenderBundleEncoder(descriptor);
	}
	/**
	* Finishes recording the current render bundle and restores the previous render pass encoder.
	* @returns The recorded {@link RenderBundle}, ready to be executed via {@link executeBundle} and
	* stamped with the pipeline state it baked so {@link isBundleValid} can vet it on later frames.
	*/
	endBundle() {
		const encoder = this.renderPassEncoder;
		if (!encoder || !("finish" in encoder)) throw new Error("endBundle called without an active render bundle.");
		const gpuBundle = encoder.finish({ label: this._bundleLabel });
		this.renderPassEncoder = this._passEncoder;
		this._clearCache();
		return new RenderBundle(gpuBundle, this._bundleStateKey, this._gpu.device, this._bundleLabel);
	}
	/**
	* Checks whether a recorded bundle can still be replayed against the render target that is
	* bound now.
	*
	* A bundle permanently bakes the attachment state it was recorded with — color format(s),
	* color target count, depth/stencil format, sample count — and WebGPU rejects the entire
	* command buffer if any of it differs at execute time. It also bakes the front-face winding of
	* its pipelines, which WebGPU does *not* validate: once the target's {@link RenderTarget.flipY}
	* parity changes, replaying silently renders geometry inside out.
	*
	* Ask before replaying rather than after: only the caller owns the draw commands, so only the
	* caller can re-record. A missing bundle reports `false`, so `!isBundleValid(bundles[i])` reads
	* correctly on the first frame, before anything has been recorded.
	* @param bundle - The bundle to check, as returned by {@link endBundle}.
	* @returns `true` if the bundle is safe to execute right now, `false` if it must be re-recorded.
	*/
	isBundleValid(bundle) {
		return bundle?.stateKey === this._renderer.pipeline.bundleStateKey && bundle.device === this._gpu.device;
	}
	/**
	* Replays previously recorded render bundles on the current render pass.
	* The bound state cache is cleared since a bundle may set its own pipeline, bind groups, and buffers.
	*
	* Pass a whole run of bundles rather than calling this once per bundle: WebGPU resets the pass
	* state after every call, so N calls cost N cache clears and N trips through the binding layer
	* for exactly the same result.
	*
	* Every bundle must have been recorded against a matching render target — check with
	* {@link isBundleValid} first and re-record if it says no, as Pixi cannot rebuild your draw
	* commands for you.
	* @param bundle - The render bundle to execute, or a run of them to execute in one call.
	*/
	executeBundle(bundle) {
		const gpuBundles = [];
		if (Array.isArray(bundle)) for (let i = 0; i < bundle.length; i++) gpuBundles[i] = this._getGpuBundle(bundle[i]);
		else gpuBundles[0] = this._getGpuBundle(bundle);
		this._clearCache();
		this._passEncoder.executeBundles(gpuBundles);
	}
	/**
	* Unwraps a bundle for {@link executeBundle}, complaining first if it no longer matches the
	* bound render target — the winding half of that mismatch is invisible otherwise, since WebGPU
	* validates attachments but not front-face order.
	* @param bundle - The bundle being executed.
	* @returns The native bundle to hand to `executeBundles`.
	*/
	_getGpuBundle(bundle) {
		if (!this.isBundleValid(bundle)) warn(`Render bundle ${bundle?.label ?? "(unlabeled)"} was recorded against a different render target state or on a lost device. Re-record it \u2014 replaying it will either be rejected by WebGPU or draw with the wrong winding. Check encoder.isBundleValid(bundle) before executing.`);
		return bundle.gpuBundle;
	}
	setViewport(viewport) {
		this._passEncoder.setViewport(viewport.x, viewport.y, viewport.width, viewport.height, 0, 1);
	}
	/**
	* Sets the stencil reference value for subsequent draws. This is a pass-level command, so it
	* always targets the real render pass — not a bundle encoder, which cannot set stencil state.
	* @param stencilReference - The stencil reference value to use.
	*/
	setStencilReference(stencilReference) {
		this._passEncoder.setStencilReference(stencilReference);
	}
	setPipelineFromGeometryProgramAndState(geometry, program, state, topology, overrides) {
		const pipeline = this._renderer.pipeline.getPipeline(geometry, program, state, topology, overrides);
		this.setPipeline(pipeline);
	}
	setPipeline(pipeline) {
		if (this._boundPipeline === pipeline) return;
		this._boundPipeline = pipeline;
		this.renderPassEncoder.setPipeline(pipeline);
	}
	_setVertexBuffer(index, buffer) {
		if (this._boundVertexBuffer[index] === buffer) return;
		this._boundVertexBuffer[index] = buffer;
		this.renderPassEncoder.setVertexBuffer(index, this._renderer.buffer.updateBuffer(buffer));
	}
	_setIndexBuffer(buffer) {
		if (this._boundIndexBuffer === buffer) return;
		this._boundIndexBuffer = buffer;
		const indexFormat = buffer.data.BYTES_PER_ELEMENT === 2 ? "uint16" : "uint32";
		this.renderPassEncoder.setIndexBuffer(this._renderer.buffer.updateBuffer(buffer), indexFormat);
	}
	resetBindGroup(index) {
		const slot = this._boundBindGroup[index];
		slot.bindGroup = null;
		slot.program = null;
		slot.entry = null;
	}
	setBindGroup(index, bindGroup, program) {
		const slot = this._boundBindGroup[index];
		if (slot.bindGroup === bindGroup && slot.program === program && slot.entry === bindGroup._gpuEntry) return;
		slot.bindGroup = bindGroup;
		slot.program = program;
		bindGroup._touch(this._renderer.gc.now);
		const gpuBindGroup = this._renderer.bindGroup.getBindGroup(bindGroup, program, index);
		slot.entry = bindGroup._gpuEntry;
		this.renderPassEncoder.setBindGroup(index, gpuBindGroup);
	}
	setGeometry(geometry, program) {
		const buffersToBind = this._renderer.pipeline.getBufferNamesToBind(geometry, program);
		for (let i = 0; i < buffersToBind.length; i++) this._setVertexBuffer(i, geometry.attributes[buffersToBind[i]].buffer);
		if (geometry.indexBuffer) this._setIndexBuffer(geometry.indexBuffer);
	}
	_setShaderBindGroups(shader, skipSync) {
		const program = shader.gpuProgram;
		const layout = program.layout;
		for (let i = 0; i < layout.length; i++) {
			const bindGroup = shader.groups[i];
			if (!layout[i] || !bindGroup) continue;
			if (!skipSync) this._syncBindGroup(bindGroup);
			this.setBindGroup(i, bindGroup, program);
		}
	}
	_syncBindGroup(bindGroup) {
		const resources = bindGroup.resources;
		const keys = bindGroup._resourceKeys;
		for (let i = 0; i < keys.length; i++) {
			const resource = resources[keys[i]];
			if (!resource) continue;
			if (resource.isUniformGroup) this._renderer.ubo.updateUniformGroup(resource);
		}
	}
	draw(options) {
		const { geometry, shader, state, topology, size, start, baseVertex, instanceCount, skipSync, firstInstance } = options;
		this.setPipelineFromGeometryProgramAndState(geometry, shader.gpuProgram, state, topology, shader._overrides);
		this.setGeometry(geometry, shader.gpuProgram);
		this._setShaderBindGroups(shader, skipSync);
		if (geometry.indexBuffer) this.renderPassEncoder.drawIndexed(size || geometry.indexCount || geometry.indexBuffer.data.length, instanceCount ?? geometry.instanceCount, start || 0, baseVertex || 0, firstInstance || 0);
		else this.renderPassEncoder.draw(size || geometry.vertexCount, instanceCount ?? geometry.instanceCount, start || 0, firstInstance || 0);
	}
	/**
	* Sets up the pipeline, geometry, and bind groups then issues an indirect draw call.
	* Uses `drawIndexedIndirect` when the geometry has an index buffer, otherwise `drawIndirect`.
	* Draw parameters (vertex count, instance count, etc.) are read from the indirect buffer on the GPU.
	* @param options - The draw options.
	* @param options.geometry - The geometry to draw.
	* @param options.shader - The shader to use.
	* @param options.state - Optional render state (blending, depth, etc.).
	* @param options.topology - Optional primitive topology override.
	* @param options.skipSync - If true, skips syncing uniform groups to their GPU buffers.
	* @param options.indirectBuffer - The GPU buffer containing the indirect draw parameters.
	* @param options.indirectOffset - Byte offset into the indirect buffer.
	*/
	drawIndirect(options) {
		const { geometry, shader, state, topology, skipSync, indirectBuffer, indirectOffset } = options;
		this.setPipelineFromGeometryProgramAndState(geometry, shader.gpuProgram, state, topology, shader._overrides);
		this.setGeometry(geometry, shader.gpuProgram);
		this._setShaderBindGroups(shader, skipSync);
		if (geometry.indexBuffer) this.renderPassEncoder.drawIndexedIndirect(indirectBuffer, indirectOffset);
		else this.renderPassEncoder.drawIndirect(indirectBuffer, indirectOffset);
	}
	finishRenderPass() {
		if (this._passEncoder) {
			this._passEncoder.end();
			this.renderPassEncoder = null;
			this._passEncoder = null;
		}
	}
	postrender() {
		this.finishRenderPass();
		this._gpu.device.queue.submit([this.commandEncoder.finish()]);
		this._resolveCommandFinished();
		this.commandEncoder = null;
	}
	_clearCache() {
		for (let i = 0; i < 16; i++) {
			const slot = this._boundBindGroup[i];
			slot.bindGroup = null;
			slot.program = null;
			slot.entry = null;
			this._boundVertexBuffer[i] = null;
		}
		this._boundIndexBuffer = null;
		this._boundPipeline = null;
	}
	destroy() {
		this._renderer = null;
		this._gpu = null;
		this._boundBindGroup = null;
		this._boundVertexBuffer = null;
		this._boundIndexBuffer = null;
		this._boundPipeline = null;
		this.renderPassEncoder = null;
		this._passEncoder = null;
	}
	contextChange(gpu) {
		this._gpu = gpu;
	}
};
/** @ignore */
GpuEncoderSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "encoder",
	priority: 1
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/GpuLimitsSystem.mjs
var GpuLimitsSystem = class {
	constructor(renderer) {
		/** Whether the GPU supports pipeline-level `constants` (WGSL `override`). Falls back to source baking when `false`. */
		this.supportsOverrideConstants = false;
		this._renderer = renderer;
	}
	contextChange() {
		const device = this._renderer.device.gpu.device;
		this.maxTextures = Math.min(device.limits.maxSampledTexturesPerShaderStage, device.limits.maxSamplersPerShaderStage);
		this.maxBatchableTextures = this.maxTextures;
		this.minUniformBufferOffsetAlignment = device.limits.minUniformBufferOffsetAlignment;
		this._detectOverrideConstantsSupport(device);
	}
	_detectOverrideConstantsSupport(device) {
		device.pushErrorScope("validation");
		const testModule = device.createShaderModule({ code: "override TEST_VALUE: f32 = 0.0;\n@compute @workgroup_size(1) fn main() {}" });
		device.createComputePipeline({
			layout: "auto",
			compute: {
				module: testModule,
				entryPoint: "main",
				constants: { TEST_VALUE: 1 }
			}
		});
		device.popErrorScope().then((error) => {
			this.supportsOverrideConstants = !error;
		});
	}
	destroy() {}
};
/** @ignore */
GpuLimitsSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "limits"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/GpuStencilSystem.mjs
var GpuStencilSystem = class {
	constructor(renderer) {
		this._renderer = renderer;
		renderer.renderTarget.onRenderTargetChange.add(this);
	}
	contextChange() {
		this._activeGpuRenderTarget = null;
	}
	onRenderTargetChange(renderTarget) {
		const gpuRenderTarget = this._renderer.renderTarget.getGpuRenderTarget(renderTarget);
		this._activeRenderTarget = renderTarget;
		this._activeGpuRenderTarget = gpuRenderTarget;
		this.setStencilMode(gpuRenderTarget.stencilMode, gpuRenderTarget.stencilReference);
	}
	setStencilMode(stencilMode, stencilReference) {
		const gpuRenderTarget = this._activeGpuRenderTarget ?? (this._activeGpuRenderTarget = this._renderer.renderTarget.getGpuRenderTarget(this._activeRenderTarget));
		gpuRenderTarget.stencilMode = stencilMode;
		gpuRenderTarget.stencilReference = stencilReference;
		const renderer = this._renderer;
		renderer.pipeline.setStencilMode(stencilMode);
		renderer.encoder.setStencilReference(stencilReference);
	}
	destroy() {
		this._renderer.renderTarget.onRenderTargetChange.remove(this);
		this._renderer = null;
		this._activeRenderTarget = null;
		this._activeGpuRenderTarget = null;
	}
};
/** @ignore */
GpuStencilSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "stencil"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/shader/utils/createUboElementsWGSL.mjs
var WGSL_ALIGN_SIZE_DATA = {
	i32: {
		align: 4,
		size: 4
	},
	u32: {
		align: 4,
		size: 4
	},
	f32: {
		align: 4,
		size: 4
	},
	f16: {
		align: 2,
		size: 2
	},
	"vec2<i32>": {
		align: 8,
		size: 8
	},
	"vec2<u32>": {
		align: 8,
		size: 8
	},
	"vec2<f32>": {
		align: 8,
		size: 8
	},
	"vec2<f16>": {
		align: 4,
		size: 4
	},
	"vec3<i32>": {
		align: 16,
		size: 12
	},
	"vec3<u32>": {
		align: 16,
		size: 12
	},
	"vec3<f32>": {
		align: 16,
		size: 12
	},
	"vec3<f16>": {
		align: 8,
		size: 6
	},
	"vec4<i32>": {
		align: 16,
		size: 16
	},
	"vec4<u32>": {
		align: 16,
		size: 16
	},
	"vec4<f32>": {
		align: 16,
		size: 16
	},
	"vec4<f16>": {
		align: 8,
		size: 8
	},
	"mat2x2<f32>": {
		align: 8,
		size: 16
	},
	"mat2x2<f16>": {
		align: 4,
		size: 8
	},
	"mat3x2<f32>": {
		align: 8,
		size: 24
	},
	"mat3x2<f16>": {
		align: 4,
		size: 12
	},
	"mat4x2<f32>": {
		align: 8,
		size: 32
	},
	"mat4x2<f16>": {
		align: 4,
		size: 16
	},
	"mat2x3<f32>": {
		align: 16,
		size: 32
	},
	"mat2x3<f16>": {
		align: 8,
		size: 16
	},
	"mat3x3<f32>": {
		align: 16,
		size: 48
	},
	"mat3x3<f16>": {
		align: 8,
		size: 24
	},
	"mat4x3<f32>": {
		align: 16,
		size: 64
	},
	"mat4x3<f16>": {
		align: 8,
		size: 32
	},
	"mat2x4<f32>": {
		align: 16,
		size: 32
	},
	"mat2x4<f16>": {
		align: 8,
		size: 16
	},
	"mat3x4<f32>": {
		align: 16,
		size: 48
	},
	"mat3x4<f16>": {
		align: 8,
		size: 24
	},
	"mat4x4<f32>": {
		align: 16,
		size: 64
	},
	"mat4x4<f16>": {
		align: 8,
		size: 32
	}
};
function createUboElementsWGSL(uniformData) {
	const uboElements = uniformData.map((data) => ({
		data,
		offset: 0,
		size: 0
	}));
	let offset = 0;
	for (let i = 0; i < uboElements.length; i++) {
		const uboElement = uboElements[i];
		let size = WGSL_ALIGN_SIZE_DATA[uboElement.data.type].size;
		const align = WGSL_ALIGN_SIZE_DATA[uboElement.data.type].align;
		if (!WGSL_ALIGN_SIZE_DATA[uboElement.data.type]) throw new Error(`[Pixi.js] WebGPU UniformBuffer: Unknown type ${uboElement.data.type}`);
		if (uboElement.data.size > 1) size = Math.max(size, align) * uboElement.data.size;
		offset = Math.ceil(offset / align) * align;
		uboElement.size = size;
		uboElement.offset = offset;
		offset += size;
	}
	offset = Math.ceil(offset / 16) * 16;
	return {
		uboElements,
		size: offset
	};
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/shader/utils/generateArraySyncWGSL.mjs
function generateArraySyncWGSL(uboElement, offsetToAdd) {
	const { size, align } = WGSL_ALIGN_SIZE_DATA[uboElement.data.type];
	const remainder = (Math.max(size, align) - size) / 4;
	const data = uboElement.data.type.indexOf("i32") >= 0 ? "dataInt32" : "data";
	return `
         v = uv.${uboElement.data.name};
         ${offsetToAdd !== 0 ? `offset += ${offsetToAdd};` : ""}

         arrayOffset = offset;

         t = 0;

         for(var i=0; i < ${uboElement.data.size}; i++)
         {
             for(var j = 0; j < ${size / 4}; j++)
             {
                 ${data}[arrayOffset++] = v[t++];
             }
             ${remainder !== 0 ? `arrayOffset += ${remainder};` : ""}
         }
     `;
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/shader/utils/createUboSyncFunctionWGSL.mjs
function createUboSyncFunctionWGSL(uboElements) {
	return compileBufferSync(uboElements, uboSyncFunctionsWGSL, generateArraySyncWGSL);
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/GpuUboSystem.mjs
var GpuUboSystem = class extends UboSystem {
	constructor() {
		super({
			createUboElements: createUboElementsWGSL,
			generateUboSync: createUboSyncFunctionWGSL
		});
	}
};
/** @ignore */
GpuUboSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "ubo"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/GpuUniformBatchPipe.mjs
var minUniformOffsetAlignment = 128;
var GpuUniformBatchPipe = class {
	constructor(renderer) {
		this._bindGroupHash = /* @__PURE__ */ Object.create(null);
		this._buffers = [];
		this._bindGroups = [];
		this._bufferResources = [];
		this._renderer = renderer;
		this._batchBuffer = new UboBatch({ minUniformOffsetAlignment });
		const totalBuffers = 256 / minUniformOffsetAlignment;
		for (let i = 0; i < totalBuffers; i++) this._buffers.push(new Buffer({
			data: this._batchBuffer.data,
			usage: BufferUsage.UNIFORM | BufferUsage.COPY_DST
		}));
	}
	renderEnd() {
		this._uploadBindGroups();
		this._resetBindGroups();
	}
	_resetBindGroups() {
		this._bindGroupHash = /* @__PURE__ */ Object.create(null);
		this._batchBuffer.clear();
	}
	getUniformBindGroup(group, duplicate) {
		if (!duplicate && this._bindGroupHash[group.uid]) return this._bindGroupHash[group.uid];
		this._renderer.ubo.ensureUniformGroup(group);
		const data = group.buffer.data;
		const offset = this._batchBuffer.addEmptyGroup(data.length);
		this._renderer.ubo.syncUniformGroup(group, this._batchBuffer.data, offset / 4);
		this._bindGroupHash[group.uid] = this._getBindGroup(offset / minUniformOffsetAlignment);
		return this._bindGroupHash[group.uid];
	}
	getUboResource(group) {
		this._renderer.ubo.updateUniformGroup(group);
		const data = group.buffer.data;
		const offset = this._batchBuffer.addGroup(data);
		return this._getBufferResource(offset / minUniformOffsetAlignment);
	}
	getArrayBindGroup(data) {
		const offset = this._batchBuffer.addGroup(data);
		return this._getBindGroup(offset / minUniformOffsetAlignment);
	}
	getArrayBufferResource(data) {
		const index = this._batchBuffer.addGroup(data) / minUniformOffsetAlignment;
		return this._getBufferResource(index);
	}
	_getBufferResource(index) {
		if (!this._bufferResources[index]) {
			const buffer = this._buffers[index % 2];
			this._bufferResources[index] = new BufferResource({
				buffer,
				offset: (index / 2 | 0) * 256,
				size: minUniformOffsetAlignment
			});
		}
		return this._bufferResources[index];
	}
	_getBindGroup(index) {
		if (!this._bindGroups[index]) {
			const bindGroup = new BindGroup({ 0: this._getBufferResource(index) });
			this._bindGroups[index] = bindGroup;
		}
		return this._bindGroups[index];
	}
	_uploadBindGroups() {
		const bufferSystem = this._renderer.buffer;
		const firstBuffer = this._buffers[0];
		firstBuffer.update(this._batchBuffer.byteIndex);
		bufferSystem.updateBuffer(firstBuffer);
		const data = this._batchBuffer.data;
		const size = this._batchBuffer.byteIndex - minUniformOffsetAlignment;
		if (size <= 0) return;
		for (let i = 1; i < this._buffers.length; i++) this._renderer.gpu.device.queue.writeBuffer(bufferSystem.getGPUBuffer(this._buffers[i]), 0, data.buffer, data.byteOffset + minUniformOffsetAlignment, size);
	}
	destroy() {
		for (let i = 0; i < this._bindGroups.length; i++) this._bindGroups[i]?.destroy();
		this._bindGroups = null;
		this._bindGroupHash = null;
		for (let i = 0; i < this._buffers.length; i++) this._buffers[i].destroy();
		this._buffers = null;
		for (let i = 0; i < this._bufferResources.length; i++) this._bufferResources[i].destroy();
		this._bufferResources = null;
		this._batchBuffer.destroy();
		this._renderer = null;
	}
};
/** @ignore */
GpuUniformBatchPipe.extension = {
	type: [ExtensionType.WebGPUPipes],
	name: "uniformBatch"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/pipeline/PipelineSystem.mjs
var topologyStringToId = {
	"point-list": 0,
	"line-list": 1,
	"line-strip": 2,
	"triangle-list": 3,
	"triangle-strip": 4
};
var emptyOverrides = new ShaderOverrides({});
var depthStencilFormatMap = {
	"depth24plus-stencil8": {
		depth: true,
		stencil: true,
		index: 1
	},
	depth24plus: {
		depth: true,
		stencil: false,
		index: 2
	},
	depth32float: {
		depth: true,
		stencil: false,
		index: 3
	},
	"depth32float-stencil8": {
		depth: true,
		stencil: true,
		index: 4
	},
	depth16unorm: {
		depth: true,
		stencil: false,
		index: 5
	},
	stencil8: {
		depth: false,
		stencil: true,
		index: 6
	}
};
var emptyDepthStencilFormatData = {
	depth: false,
	stencil: false,
	index: 0
};
function bakeOverridesIntoSource(source, overrides) {
	for (const [name, value] of Object.entries(overrides)) {
		const re = new RegExp(`override\\s+${name}\\s*:\\s*(\\w+)\\s*(?:=[^;]*)?;`);
		source = source.replace(re, (_, type) => {
			let lit;
			if (type === "u32") lit = `${Math.trunc(value)}u`;
			else if (type === "i32") lit = `${Math.trunc(value)}`;
			else lit = Number.isInteger(value) ? `${value}.0` : `${value}`;
			return `const ${name}: ${type} = ${lit};`;
		});
	}
	return source;
}
function getGraphicsStateKey(geometryLayout, shaderKey, state, blendMode, topology, overrideId) {
	return geometryLayout * 35184372088832 + shaderKey * 536870912 + overrideId * 16384 + (state << 8) + (blendMode << 3) + topology;
}
var colorFormatIds = /* @__PURE__ */ Object.create(null);
var nextColorFormatId = 0;
function getColorFormatId(formats) {
	let id = colorFormatIds[formats];
	if (id === void 0) id = colorFormatIds[formats] = nextColorFormatId++;
	return id;
}
function getGlobalStateKey(stencilStateId, multiSampleCount, colorMask, depthStencilFormat, colorFormatId, depthReadOnly, invertFrontFace) {
	return colorFormatId << 13 | invertFrontFace << 12 | depthStencilFormat << 9 | colorMask << 5 | stencilStateId << 2 | depthReadOnly << 1 | multiSampleCount;
}
function getBundleStateKey(multiSampleCount, depthStencilFormat, depthReadOnly, stencilReadOnly, invertFrontFace, colorFormatId) {
	return colorFormatId << 7 | invertFrontFace << 6 | stencilReadOnly << 5 | depthReadOnly << 4 | depthStencilFormat << 1 | multiSampleCount;
}
var PipelineSystem = class {
	constructor(renderer) {
		this._moduleCache = /* @__PURE__ */ Object.create(null);
		this._bufferLayoutsCache = /* @__PURE__ */ Object.create(null);
		this._bindingNamesCache = /* @__PURE__ */ Object.create(null);
		this._pipeCache = /* @__PURE__ */ new Map();
		this._pipeStateCaches = /* @__PURE__ */ Object.create(null);
		this._colorMask = 15;
		this._multisampleCount = 1;
		this._colorFormats = ["bgra8unorm"];
		this._colorFormatId = getColorFormatId("bgra8unorm");
		this._depthStencilFormat = "depth24plus-stencil8";
		this._depthStencilFormatData = emptyDepthStencilFormatData;
		this._depthReadOnly = false;
		this._stencilReadOnly = false;
		this._invertFrontFace = false;
		this._renderer = renderer;
	}
	contextChange(gpu) {
		this._gpu = gpu;
		this._moduleCache = /* @__PURE__ */ Object.create(null);
		this._pipeStateCaches = /* @__PURE__ */ Object.create(null);
		this.setStencilMode(STENCIL_MODES.DISABLED);
		this._updatePipeHash();
	}
	setMultisampleCount(multisampleCount) {
		if (this._multisampleCount === multisampleCount) return;
		this._multisampleCount = multisampleCount;
		this._updatePipeHash();
	}
	setRenderTarget(renderTarget) {
		const colorTexture = renderTarget.colorAttachments[0]?.texture;
		this._multisampleCount = colorTexture?.source.antialias ? 4 : 1;
		this._setColorFormats(renderTarget);
		this._depthStencilFormat = renderTarget.depthStencilAttachment?.texture.format;
		this._depthStencilFormatData = depthStencilFormatMap[this._depthStencilFormat] || emptyDepthStencilFormatData;
		this._depthReadOnly = renderTarget.depthStencilAttachment?.depthReadOnly ?? false;
		this._stencilReadOnly = renderTarget.depthStencilAttachment?.stencilReadOnly ?? this._depthReadOnly;
		this._invertFrontFace = this._renderer.renderTarget.isFrontFaceInverted(renderTarget, renderTarget.flipY);
		this._updatePipeHash();
	}
	setColorMask(colorMask) {
		if (this._colorMask === colorMask) return;
		this._colorMask = colorMask;
		this._updatePipeHash();
	}
	setStencilMode(stencilMode) {
		if (this._stencilMode === stencilMode) return;
		this._stencilMode = stencilMode;
		this._stencilState = GpuStencilModesToPixi[stencilMode];
		this._updatePipeHash();
	}
	/**
	* A packed key for everything a render bundle recorded right now would bake into itself: the
	* attachment state WebGPU validates when the bundle is executed (color format(s), color target
	* count, depth/stencil format, sample count, read-only aspects), plus the front-face winding
	* its pipelines capture — which WebGPU does *not* validate.
	*
	* Equal keys mean a bundle recorded then is compatible with, and correct for, the pass now;
	* different keys mean it has to be re-recorded before it is replayed. Comparing the two is
	* what {@link GpuEncoderSystem.isBundleValid} does.
	*
	* `colorMask` and `stencilMode` are deliberately left out, unlike the pipeline cache key: they
	* are ambient draw state a bundle bakes per-pipeline as it records, so their value at execute
	* time says nothing about whether the bundle is still good.
	*/
	get bundleStateKey() {
		const formatData = this._depthStencilFormatData;
		return getBundleStateKey(this._multisampleCount === 1 ? 0 : 1, formatData.index, formatData.depth && this._depthReadOnly ? 1 : 0, formatData.stencil && this._stencilReadOnly ? 1 : 0, this._invertFrontFace ? 1 : 0, this._colorFormatId);
	}
	/**
	* Builds a `GPURenderBundleEncoderDescriptor` that matches the current render target
	* configuration (color formats, sample count, depth/stencil format, and which of its aspects
	* are read-only).
	* Used by {@link GpuEncoderSystem.beginBundle} to create a compatible render bundle encoder.
	* @returns A descriptor for creating a GPURenderBundleEncoder.
	*/
	getBundleDescriptor() {
		const descriptor = {
			colorFormats: this._colorFormats.slice(),
			sampleCount: this._multisampleCount
		};
		const formatData = this._depthStencilFormatData;
		if (formatData.depth || formatData.stencil) {
			descriptor.depthStencilFormat = this._depthStencilFormat;
			if (formatData.depth && this._depthReadOnly) descriptor.depthReadOnly = true;
			if (formatData.stencil && this._stencilReadOnly) descriptor.stencilReadOnly = true;
		}
		return descriptor;
	}
	setPipeline(geometry, program, state, passEncoder) {
		const pipeline = this.getPipeline(geometry, program, state);
		passEncoder.setPipeline(pipeline);
	}
	/**
	* Generates a key for the pipeline.advanced usage only.
	* @param geometry - The geometry to get the key for
	* @param program - The program to get the key for
	* @param state - The state to get the key for
	* @param topology - The topology to get the key for
	* @param overrides - The overrides to get the key for
	* @returns The key for the pipeline
	*/
	getPipelineKey(geometry, program, state, topology, overrides) {
		if (!geometry._layoutKey) {
			ensureAttributes(geometry, program.attributeData);
			this._generateBufferKey(geometry);
		}
		return getGraphicsStateKey(geometry._layoutKey, program._layoutKey, state.data, state._blendModeId, topologyStringToId[topology], overrides.id);
	}
	getPipeline(geometry, program, state, topology, overrides) {
		if (!geometry._layoutKey) {
			ensureAttributes(geometry, program.attributeData);
			this._generateBufferKey(geometry);
		}
		topology || (topology = geometry.topology);
		overrides || (overrides = emptyOverrides);
		const key = getGraphicsStateKey(geometry._layoutKey, program._layoutKey, state.data, state._blendModeId, topologyStringToId[topology], overrides.id);
		let pipeline = this._pipeCache.get(key);
		if (!pipeline) {
			pipeline = this._createPipeline(geometry, program, state, topology, overrides);
			this._pipeCache.set(key, pipeline);
		}
		return pipeline;
	}
	_createPipeline(geometry, program, state, topology, overrides) {
		const device = this._gpu.device;
		const buffers = this._createVertexBufferLayouts(geometry, program);
		const blendModes = this._renderer.state.getColorTargets(state, this._colorFormats);
		const writeMask = this._stencilMode === STENCIL_MODES.RENDERING_MASK_ADD ? 0 : this._colorMask;
		this._applyFragmentOutputs(blendModes, program, writeMask);
		const layout = this._renderer.shader.getProgramData(program).pipeline;
		const hasOverrides = Object.keys(overrides.data).length > 0;
		let vertexSource = program.vertex.source;
		let fragmentSource = program.fragment.source;
		let constants;
		if (hasOverrides) {
			if (this._renderer.limits.supportsOverrideConstants) constants = overrides.data;
			else {
				vertexSource = bakeOverridesIntoSource(vertexSource, overrides.data);
				fragmentSource = bakeOverridesIntoSource(fragmentSource, overrides.data);
			}
		}
		const descriptor = {
			vertex: {
				module: this._getModule(vertexSource),
				entryPoint: program.vertex.entryPoint,
				constants,
				buffers
			},
			fragment: {
				module: this._getModule(fragmentSource),
				entryPoint: program.fragment.entryPoint,
				targets: blendModes,
				constants
			},
			primitive: {
				topology,
				cullMode: state.culling ? "back" : "none",
				frontFace: state.clockwiseFrontFace !== this._invertFrontFace ? "cw" : "ccw"
			},
			layout,
			multisample: { count: this._multisampleCount },
			label: program.name ? `PIXI Pipeline (${program.name})` : `PIXI Pipeline`
		};
		if (this._depthStencilFormatData.depth || this._depthStencilFormatData.stencil) {
			const formatData = this._depthStencilFormatData;
			descriptor.depthStencil = {
				...this._stencilState,
				format: this._depthStencilFormat,
				depthWriteEnabled: formatData.depth ? state.depthMask && !this._depthReadOnly : false,
				depthCompare: formatData.depth && state.depthTest ? "less" : "always"
			};
		}
		return device.createRenderPipeline(descriptor);
	}
	_getModule(code) {
		return this._moduleCache[code] || this._createModule(code);
	}
	_createModule(code) {
		const device = this._gpu.device;
		this._moduleCache[code] = device.createShaderModule({ code });
		return this._moduleCache[code];
	}
	/**
	* Generates and caches a numeric layout key on the geometry based on its sorted attribute
	* descriptors (offset, format, stride, instancing). Geometries with identical attribute
	* layouts share the same key, enabling pipeline reuse.
	* @param geometry - The geometry to generate a layout key for.
	*/
	_generateBufferKey(geometry) {
		const keyGen = [];
		let index = 0;
		const attributeKeys = Object.keys(geometry.attributes).sort();
		for (let i = 0; i < attributeKeys.length; i++) {
			const attribute = geometry.attributes[attributeKeys[i]];
			keyGen[index++] = attribute.offset;
			keyGen[index++] = attribute.format;
			keyGen[index++] = attribute.stride;
			keyGen[index++] = attribute.instance;
		}
		const stringKey = keyGen.join("|");
		geometry._layoutKey = createIdFromString(stringKey, "geometry");
		return geometry._layoutKey;
	}
	_generateAttributeLocationsKey(program) {
		const keyGen = [];
		let index = 0;
		const attributeKeys = Object.keys(program.attributeData).sort();
		for (let i = 0; i < attributeKeys.length; i++) {
			const attribute = program.attributeData[attributeKeys[i]];
			keyGen[index++] = attribute.location;
		}
		const stringKey = keyGen.join("|");
		program._attributeLocationsKey = createIdFromString(stringKey, "programAttributes");
		return program._attributeLocationsKey;
	}
	/**
	* Returns the buffer names to bind, one per vertex buffer slot.
	* This is used to bind the correct buffer to the correct location in the shader.
	* @param geometry - The geometry where to get the buffer names
	* @param program - The program where to get the buffer names
	* @returns The buffer names, indexed by vertex buffer slot.
	*/
	getBufferNamesToBind(geometry, program) {
		if (!geometry._layoutKey) {
			ensureAttributes(geometry, program.attributeData);
			this._generateBufferKey(geometry);
		}
		if (!program._attributeLocationsKey) this._generateAttributeLocationsKey(program);
		const key = geometry._layoutKey << 16 | program._attributeLocationsKey;
		if (this._bindingNamesCache[key]) return this._bindingNamesCache[key];
		const data = this._createVertexBufferLayouts(geometry, program);
		const bufferNamesToBind = [];
		const attributeData = program.attributeData;
		for (let i = 0; i < data.length; i++) {
			const shaderLocation = Object.values(data[i].attributes)[0].shaderLocation;
			for (const j in attributeData) if (attributeData[j].location === shaderLocation) {
				bufferNamesToBind[i] = j;
				break;
			}
		}
		this._bindingNamesCache[key] = bufferNamesToBind;
		return bufferNamesToBind;
	}
	_createVertexBufferLayouts(geometry, program) {
		if (!program._attributeLocationsKey) this._generateAttributeLocationsKey(program);
		const key = geometry._layoutKey << 16 | program._attributeLocationsKey;
		if (this._bufferLayoutsCache[key]) return this._bufferLayoutsCache[key];
		const vertexBuffersLayout = [];
		geometry.buffers.forEach((buffer) => {
			const bufferEntry = {
				arrayStride: 0,
				stepMode: "vertex",
				attributes: []
			};
			const bufferEntryAttributes = bufferEntry.attributes;
			for (const i in program.attributeData) {
				const attribute = geometry.attributes[i];
				if ((attribute.divisor ?? 1) !== 1) warn(`Attribute ${i} has an invalid divisor value of '${attribute.divisor}'. WebGPU only supports a divisor value of 1`);
				if (attribute.buffer === buffer) {
					bufferEntry.arrayStride = attribute.stride;
					bufferEntry.stepMode = attribute.instance ? "instance" : "vertex";
					bufferEntryAttributes.push({
						shaderLocation: program.attributeData[i].location,
						offset: attribute.offset,
						format: attribute.format
					});
				}
			}
			if (bufferEntryAttributes.length) vertexBuffersLayout.push(bufferEntry);
		});
		this._bufferLayoutsCache[key] = vertexBuffersLayout;
		return vertexBuffersLayout;
	}
	/**
	* Reads the color attachment formats off a render target and interns the list. A one-attachment
	* list joins to its bare format, so that target keeps the id it has always had; a depth-only
	* target has an empty list.
	* @param renderTarget - the render target being bound
	*/
	_setColorFormats(renderTarget) {
		const attachments = renderTarget.colorAttachments;
		const formats = this._colorFormats;
		formats.length = attachments.length;
		for (let i = 0; i < attachments.length; i++) formats[i] = attachments[i].texture.format;
		this._colorFormatId = getColorFormatId(formats.join("|"));
	}
	/**
	* Writes only the attachments the fragment shader has an output for: WebGPU rejects a non-zero
	* write mask on a target the shader doesn't write, and leaving it alone is what a draw that
	* doesn't output to it means. The program is part of the per-draw key, so this needs no key
	* bits of its own.
	* @param targets - the color targets, one per attachment
	* @param program - the program whose fragment outputs decide which targets are written
	* @param writeMask - the mask for every written target
	*/
	_applyFragmentOutputs(targets, program, writeMask) {
		const outputs = program.fragmentOutputMask ?? -1;
		for (let i = 0; i < targets.length; i++) {
			const written = (outputs & 1 << i) !== 0;
			targets[i].writeMask = written ? writeMask : 0;
			if (!written) targets[i].blend = void 0;
		}
	}
	_updatePipeHash() {
		var _a;
		const key = getGlobalStateKey(this._stencilMode, this._multisampleCount === 1 ? 0 : 1, this._colorMask, this._depthStencilFormatData.index, this._colorFormatId, this._depthReadOnly ? 1 : 0, this._invertFrontFace ? 1 : 0);
		this._pipeCache = (_a = this._pipeStateCaches)[key] ?? (_a[key] = /* @__PURE__ */ new Map());
	}
	destroy() {
		this._bufferLayoutsCache = null;
		this._pipeCache = null;
		this._gpu = null;
		this._renderer = null;
		this._bindingNamesCache = null;
		this._pipeStateCaches = null;
		this._moduleCache = null;
	}
};
/** @ignore */
PipelineSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "pipeline"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/renderTarget/GpuDepthCopy.mjs
var GpuDepthCopy = class {
	constructor(renderer) {
		/** by source sample count */
		this._variants = /* @__PURE__ */ Object.create(null);
		/** one bind group per source texture, dropped with the texture when a resize replaces it */
		this._bindGroups = /* @__PURE__ */ new WeakMap();
		/** reused by every copy, so a copy allocates nothing once its pipeline and bind group exist */
		this._depthStencilAttachment = {
			view: null,
			depthLoadOp: "load",
			depthStoreOp: "store"
		};
		this._passDescriptor = {
			label: "depth-copy",
			colorAttachments: [],
			depthStencilAttachment: this._depthStencilAttachment
		};
		this._renderer = renderer;
		this._device = renderer.gpu.device;
	}
	/**
	* Records the copy of a region of a depth texture into another depth texture. Must be recorded outside a
	* render pass.
	* @param commandEncoder - the encoder to record the copy on
	* @param source - the depth texture to read, created with `TEXTURE_BINDING`; it may be multisampled
	* @param destination - the single-sample texture to write depth into; it must have a depth aspect
	* @param originSrc - the top left of the region in the source
	* @param originSrc.x - its x, in pixels
	* @param originSrc.y - its y, in pixels
	* @param size - the size of the region
	* @param size.width - its width, in pixels
	* @param size.height - its height, in pixels
	* @param originDest - where the region lands in the destination
	* @param originDest.x - its x, in pixels
	* @param originDest.y - its y, in pixels
	*/
	copy(commandEncoder, source, destination, originSrc, size, originDest) {
		var _a, _b;
		const sourceTexture = this._renderer.texture.getGpuSource(source);
		const sampleCount = sourceTexture.sampleCount;
		const variant = (_a = this._variants)[sampleCount] ?? (_a[sampleCount] = this._createVariant(sampleCount));
		let bindGroup = this._bindGroups.get(sourceTexture);
		if (!bindGroup) {
			bindGroup = this._device.createBindGroup({
				layout: variant.layout,
				entries: [{
					binding: 0,
					resource: sourceTexture.createView({ aspect: "depth-only" })
				}]
			});
			this._bindGroups.set(sourceTexture, bindGroup);
		}
		const format = destination.format;
		const attachment = this._depthStencilAttachment;
		const stencil = format.includes("stencil");
		attachment.view = this._renderer.texture.getTextureView(destination);
		attachment.stencilLoadOp = stencil ? "load" : void 0;
		attachment.stencilStoreOp = stencil ? "store" : void 0;
		const pass = commandEncoder.beginRenderPass(this._passDescriptor);
		attachment.view = null;
		const packed = (originSrc.x - originDest.x + 32768 | originSrc.y - originDest.y + 32768 << 16) >>> 0;
		pass.setViewport(originDest.x, originDest.y, size.width, size.height, 0, 1);
		pass.setPipeline((_b = variant.pipelines)[format] ?? (_b[format] = this._createPipeline(format, variant)));
		pass.setBindGroup(0, bindGroup);
		pass.draw(3, 1, 0, packed);
		pass.end();
	}
	_createVariant(sampleCount) {
		const multisampled = sampleCount > 1;
		const layout = this._device.createBindGroupLayout({ entries: [{
			binding: 0,
			visibility: GPUShaderStage.FRAGMENT,
			texture: {
				sampleType: "depth",
				multisampled
			}
		}] });
		const module = this._device.createShaderModule({
			label: "depth-copy",
			code: `
                @group(0) @binding(0) var source: ${multisampled ? "texture_depth_multisampled_2d" : "texture_depth_2d"};

                struct Varyings {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat) offset: vec2<i32>,
                };

                @vertex
                fn vertexMain(@builtin(vertex_index) i: u32, @builtin(instance_index) packed: u32) -> Varyings {
                    let pos = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
                    let offset = vec2<i32>(i32(packed & 0xffffu), i32(packed >> 16u)) - vec2<i32>(32768);

                    return Varyings(vec4<f32>(pos[i], 0.0, 1.0), offset);
                }

                @fragment
                fn fragmentMain(varyings: Varyings) -> @builtin(frag_depth) f32 {
                    return textureLoad(source, vec2<i32>(varyings.position.xy) + varyings.offset, 0);
                }
            `
		});
		return {
			layout,
			pipelineLayout: this._device.createPipelineLayout({ bindGroupLayouts: [layout] }),
			module,
			pipelines: /* @__PURE__ */ Object.create(null)
		};
	}
	_createPipeline(format, variant) {
		return this._device.createRenderPipeline({
			label: "depth-copy",
			layout: variant.pipelineLayout,
			vertex: {
				module: variant.module,
				entryPoint: "vertexMain"
			},
			fragment: {
				module: variant.module,
				entryPoint: "fragmentMain",
				targets: []
			},
			depthStencil: {
				format,
				depthWriteEnabled: true,
				depthCompare: "always"
			}
		});
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/renderTarget/GpuMsaaRestore.mjs
var GpuMsaaRestore = class {
	constructor(renderer) {
		/** per attachment layout, one pipeline per colour attachment */
		this._pipelines = /* @__PURE__ */ Object.create(null);
		this._modules = /* @__PURE__ */ Object.create(null);
		/** one bind group per back texture, dropped with the texture when a resize replaces it */
		this._bindGroups = /* @__PURE__ */ new WeakMap();
		this._renderer = renderer;
		this._device = renderer.gpu.device;
		this._layout = this._device.createBindGroupLayout({ entries: [{
			binding: 0,
			visibility: GPUShaderStage.FRAGMENT,
			texture: { sampleType: "unfilterable-float" }
		}] });
		this._pipelineLayout = this._device.createPipelineLayout({ bindGroupLayouts: [this._layout] });
	}
	/**
	* Copies one colour attachment's resolved image into the target's back texture, creating it on first use
	* at the attachment's size and format. Must be recorded outside a render pass.
	* @param commandEncoder - the encoder to record the copy on
	* @param renderTarget - the target being reopened
	* @param index - the colour attachment to copy
	* @param resolved - the attachment's resolved texture
	*/
	copy(commandEncoder, renderTarget, index, resolved) {
		var _a;
		const gpuRenderTarget = this._renderer.renderTarget.getGpuRenderTarget(renderTarget);
		const colorTexture = renderTarget.colorAttachments[index].texture;
		(_a = gpuRenderTarget.msaaBackTextures)[index] ?? (_a[index] = new TextureSource({
			label: "msaa-back-texture",
			width: colorTexture.width,
			height: colorTexture.height,
			resolution: colorTexture._resolution,
			format: colorTexture.format,
			autoGenerateMipmaps: false,
			autoGarbageCollect: true
		}));
		const backTexture = this._renderer.texture.getGpuSource(gpuRenderTarget.msaaBackTextures[index]);
		commandEncoder.copyTextureToTexture({ texture: resolved }, { texture: backTexture }, {
			width: Math.min(resolved.width, backTexture.width),
			height: Math.min(resolved.height, backTexture.height)
		});
	}
	/**
	* Draws one colour attachment's back texture into the multisampled buffer. Must be the first draw of the
	* pass, before any viewport or scissor is set.
	* @param pass - the pass that was just begun
	* @param renderTarget - the target the pass renders to
	* @param index - the colour attachment to restore, copied by {@link GpuMsaaRestore.copy}
	*/
	draw(pass, renderTarget, index) {
		var _a;
		const gpuRenderTarget = this._renderer.renderTarget.getGpuRenderTarget(renderTarget);
		const backTexture = this._renderer.texture.getGpuSource(gpuRenderTarget.msaaBackTextures[index]);
		let key = renderTarget.depthStencilAttachment?.texture.format ?? "";
		for (const attachment of renderTarget.colorAttachments) key += `|${attachment.texture.format}`;
		const pipelines = (_a = this._pipelines)[key] ?? (_a[key] = []);
		let bindGroup = this._bindGroups.get(backTexture);
		if (!bindGroup) {
			bindGroup = this._device.createBindGroup({
				layout: this._layout,
				entries: [{
					binding: 0,
					resource: backTexture.createView()
				}]
			});
			this._bindGroups.set(backTexture, bindGroup);
		}
		pass.setPipeline(pipelines[index] ?? (pipelines[index] = this._createPipeline(renderTarget, index)));
		pass.setBindGroup(0, bindGroup);
		pass.draw(3);
	}
	_getModule(index) {
		var _a;
		(_a = this._modules)[index] ?? (_a[index] = this._device.createShaderModule({
			label: "msaa-restore",
			code: `
                @group(0) @binding(0) var resolved: texture_2d<f32>;

                @vertex
                fn vertexMain(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
                    let pos = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));

                    return vec4<f32>(pos[i], 0.0, 1.0);
                }

                @fragment
                fn fragmentMain(@builtin(position) position: vec4<f32>) -> @location(${index}) vec4<f32> {
                    return textureLoad(resolved, vec2<i32>(position.xy), 0);
                }
            `
		}));
		return this._modules[index];
	}
	_createPipeline(renderTarget, index) {
		const depthStencilFormat = renderTarget.depthStencilAttachment?.texture.format;
		let depthStencil;
		if (depthStencilFormat) {
			depthStencil = { format: depthStencilFormat };
			if (depthStencilFormat.includes("depth")) {
				depthStencil.depthWriteEnabled = false;
				depthStencil.depthCompare = "always";
			}
		}
		const module = this._getModule(index);
		return this._device.createRenderPipeline({
			label: "msaa-restore",
			layout: this._pipelineLayout,
			vertex: {
				module,
				entryPoint: "vertexMain"
			},
			fragment: {
				module,
				entryPoint: "fragmentMain",
				targets: renderTarget.colorAttachments.map((attachment, i) => ({
					format: attachment.texture.format,
					writeMask: i === index ? GPUColorWrite.ALL : 0
				}))
			},
			depthStencil,
			multisample: { count: 4 }
		});
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/renderTarget/GpuRenderTarget.mjs
var GpuRenderTarget = class {
	constructor() {
		this.contexts = [];
		/**
		* Per canvas attachment, the canvas texture the last pass drew into. A canvas hands out a new, empty
		* texture each frame, so a different one means nothing has been drawn this frame yet.
		*/
		this.canvasTextures = [];
		/**
		* Per antialiased canvas attachment, the samples it draws into. A texture's samples are kept with its GPU
		* data (see GpuTextureSystem.getMsaaTexture), but a canvas has none, so its samples stay with the target.
		*/
		this.canvasMsaaTextures = [];
		/**
		* The user marked this multisampled target `transient` (single pass, never reopened), so its MSAA
		* depth/stencil is discarded too. Read once from the colour texture, like `msaa`. Separate from each
		* colour attachment's samples' `transient`, which is also set on every tile-based GPU.
		*/
		this.transient = false;
		this.msaaSamples = 1;
		/**
		* Per MSAA colour attachment, the copy of its resolved image that a reopened pass draws back in (see
		* GpuMsaaRestore), as FilterSystem's `backTexture` is a copy of what a filter draws over. Created on the
		* first restore, then resized with the target and destroyed with it.
		*/
		this.msaaBackTextures = [];
		/**
		* The stencil state the stencil system and the mask pipe track for this target on this renderer.
		* It lives here rather than in a uid-keyed record so it is restored when the target is bound again
		* and freed with the backend object when the target dies.
		*/
		this.stencilMode = STENCIL_MODES.DISABLED;
		/** the stencil reference value that goes with `stencilMode` */
		this.stencilReference = 0;
		/** how many stencil masks are currently pushed on this target */
		this.maskStackIndex = 0;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/texture/GpuMsaaTexture.mjs
var GpuMsaaTexture = class {
	/**
	* @param renderer - the renderer whose device makes it
	* @param source - the texture it holds the samples of, which sets its format and size
	*/
	constructor(renderer, source) {
		const { tileBased, transientAttachment } = renderer.device.extensions;
		this.transient = tileBased || source.transient;
		let usage = GPUTextureUsage.RENDER_ATTACHMENT;
		if (this.transient && transientAttachment) usage |= GPUTextureUsage.TRANSIENT_ATTACHMENT;
		this.texture = renderer.gpu.device.createTexture({
			label: source.label,
			size: {
				width: source.pixelWidth,
				height: source.pixelHeight,
				depthOrArrayLayers: source.depthOrArrayLayers
			},
			format: source.format,
			sampleCount: 4,
			mipLevelCount: 1,
			usage
		});
		this.view = this.texture.createView();
	}
	destroy() {
		this.texture.destroy();
		this.texture = null;
		this.view = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/renderTarget/GpuRenderTargetAdaptor.mjs
var canvasAllowedFormats = {
	bgra8unorm: true,
	rgba8unorm: true,
	rgba16float: true
};
function getCanvasContextFormat(format) {
	if (canvasAllowedFormats[format]) return format;
	const preferred = navigator.gpu.getPreferredCanvasFormat();
	warn(`[WebGPU] CanvasSource format '${format}' is not a valid GPUCanvasContext format. Falling back to '${preferred}'. Allowed formats are: bgra8unorm, rgba8unorm, rgba16float.`);
	return preferred;
}
var GpuRenderTargetAdaptor = class {
	constructor() {
		/**
		* The render target the currently open render pass is rendering to (plus the subresource it is
		* bound to). Used to make {@link startRenderPass} idempotent: binding the same target/mip/layer
		* again with no clear reuses the open pass instead of tearing it down and beginning a new one.
		* Reset to `null` whenever the pass is closed ({@link finishRenderPass}).
		*/
		this._activePass = null;
	}
	init(renderer, renderTargetSystem) {
		this._renderer = renderer;
		this._renderTargetSystem = renderTargetSystem;
		renderer.runners.contextChange.add(this);
		renderer.runners.destroy.add(this);
	}
	/** Drops the MSAA helpers, whose pipelines belong to the old device. The next use makes new ones. */
	contextChange() {
		this._msaaRestore = null;
		this._depthCopy = null;
	}
	destroy() {
		this._msaaRestore = null;
		this._depthCopy = null;
	}
	copyToTexture(sourceRenderSurfaceTexture, destinationTexture, originSrc, size, originDest) {
		const renderer = this._renderer;
		this.finishRenderPass();
		const baseGpuTexture = this._getGpuColorTexture(sourceRenderSurfaceTexture);
		const backGpuTexture = renderer.texture.getGpuSource(destinationTexture.source);
		renderer.encoder.commandEncoder.copyTextureToTexture({
			texture: baseGpuTexture,
			origin: originSrc
		}, {
			texture: backGpuTexture,
			origin: originDest
		}, size);
		return destinationTexture;
	}
	copyDepthTexture(source, destination, originSrc, size, originDest) {
		const renderer = this._renderer;
		this.finishRenderPass();
		const srcDepth = source.depthStencilAttachment.texture;
		const dstDepth = destination.source;
		const srcGpu = renderer.texture.getGpuSource(srcDepth);
		const dstGpu = renderer.texture.getGpuSource(dstDepth);
		const drawn = srcGpu.sampleCount > 1 || originSrc.x !== 0 || originSrc.y !== 0 || originDest.x !== 0 || originDest.y !== 0 || size.width !== srcGpu.width || size.height !== srcGpu.height || size.width !== dstGpu.width || size.height !== dstGpu.height;
		if (drawn) {
			if (srcDepth.transient) {
				warn("[RenderTargetSystem] copyDepthTexture: the source target is transient, so its multisampled depth is discarded at the end of each pass and there is nothing to copy");
				return;
			}
			if (!srcDepth.format.includes("depth") || !dstDepth.format.includes("depth")) {
				warn(`[RenderTargetSystem] copyDepthTexture: copying from an antialiased target or a region copies depth only, so both textures need a depth aspect (got '${srcDepth.format}' to '${dstDepth.format}')`);
				return;
			}
		}
		const standAlone = renderer.encoder.commandEncoder === null;
		const commandEncoder = standAlone ? renderer.gpu.device.createCommandEncoder() : renderer.encoder.commandEncoder;
		if (drawn) {
			this._depthCopy ?? (this._depthCopy = new GpuDepthCopy(renderer));
			this._depthCopy.copy(commandEncoder, srcDepth, dstDepth, originSrc, size, originDest);
		} else commandEncoder.copyTextureToTexture({ texture: srcGpu }, { texture: dstGpu }, size);
		if (standAlone) renderer.gpu.device.queue.submit([commandEncoder.finish()]);
	}
	/**
	* Opens a pass on the target. The bind's `clear` decides whether color clears, and a color
	* attachment whose own `loadOp` is `'load'` keeps its contents anyway.
	* @param renderTarget - the target to render to
	* @param clear - what to clear
	* @param clearColor - the colour for attachments without a `clearValue`
	* @param viewport - the viewport
	* @param mipLevel - the mip level to render to
	* @param layer - the array layer to render to
	*/
	startRenderPass(renderTarget, clear = true, clearColor, viewport, mipLevel = 0, layer = 0) {
		const gpuRenderTarget = this._renderTargetSystem.getGpuRenderTarget(renderTarget);
		if (layer !== 0 && gpuRenderTarget.msaa) throw new Error("[RenderTargetSystem] Rendering to array layers is not supported with MSAA render targets.");
		if (mipLevel > 0 && gpuRenderTarget.msaa) throw new Error("[RenderTargetSystem] Rendering to mip levels is not supported with MSAA render targets.");
		let clearBits = clear;
		if (typeof clear === "boolean") clearBits = clear ? CLEAR.ALL : CLEAR.NONE;
		if ((renderTarget.stencil || renderTarget.depth) && !renderTarget.depthStencilAttachment) renderTarget.ensureDepthStencilTexture();
		const hasDepthStencil = !!renderTarget.depthStencilAttachment;
		const activePass = this._activePass;
		const reuse = activePass !== null && activePass.renderTarget === renderTarget && activePass.mipLevel === mipLevel && activePass.layer === layer && activePass.depthStencil === hasDepthStencil && this._renderer.encoder.renderPassEncoder !== null && clearBits === CLEAR.NONE;
		this._renderer.pipeline.setRenderTarget(renderTarget);
		if (reuse) {
			this._renderer.encoder.setViewport(viewport);
			return;
		}
		const { descriptor, restore } = this._buildDescriptor(renderTarget, clearBits, clearColor, mipLevel, layer);
		gpuRenderTarget.descriptor = descriptor;
		const encoder = this._renderer.encoder;
		if (restore) {
			encoder.endRenderPass();
			this._beginRestoredPass(renderTarget, restore, encoder.commandEncoder, () => encoder.beginRenderPass(gpuRenderTarget));
		} else encoder.beginRenderPass(gpuRenderTarget);
		encoder.setViewport(viewport);
		this._activePass = {
			renderTarget,
			mipLevel,
			layer,
			depthStencil: hasDepthStencil
		};
	}
	finishRenderPass() {
		this._renderer.encoder.endRenderPass();
		this._activePass = null;
	}
	/**
	* Begins a pass whose MSAA colour must be restored: copies each resolved texture in `restore` into the
	* target's back textures, begins the pass, and draws them back in before anything else (see GpuMsaaRestore).
	* @param renderTarget - the target being reopened
	* @param restore - the colour attachments to restore
	* @param commandEncoder - the encoder to record the copies on, with no pass open
	* @param beginPass - begins the pass on the same encoder
	* @returns the begun pass
	*/
	_beginRestoredPass(renderTarget, restore, commandEncoder, beginPass) {
		const msaaRestore = this._msaaRestore ?? (this._msaaRestore = new GpuMsaaRestore(this._renderer));
		for (const index of restore) msaaRestore.copy(commandEncoder, renderTarget, index, this._getGpuColorTexture(renderTarget, index));
		const pass = beginPass();
		for (const index of restore) msaaRestore.draw(pass, renderTarget, index);
		return pass;
	}
	/**
	* returns the gpu texture for a color texture in the render target, the first by default
	* mainly used by the filter manager to copy the texture for blending
	* @param renderTarget
	* @param index - the color attachment to get
	* @returns a gpu texture
	*/
	_getGpuColorTexture(renderTarget, index = 0) {
		if (renderTarget.colorAttachments.length === 0) throw new Error("[GpuRenderTargetAdaptor] cannot get gpu color texture from a depth-only render target");
		const colorTexture = renderTarget.colorAttachments[index].texture;
		if (colorTexture instanceof CanvasSource && colorTexture._gpuContext) return colorTexture._gpuContext.getCurrentTexture();
		return this._renderer.texture.getGpuSource(colorTexture);
	}
	getDescriptor(renderTarget, clear, clearValue, mipLevel = 0, layer = 0) {
		return this._buildDescriptor(renderTarget, clear, clearValue, mipLevel, layer).descriptor;
	}
	/**
	* Builds the pass descriptor, along with the MSAA colour attachments it opens with `clear` in place of
	* `load`. Those buffers were discarded, so the pass must restore them before drawing.
	* @param renderTarget - the target to render to
	* @param clear - what to clear
	* @param clearValue - the colour to clear attachments that have no `clearValue` of their own to
	* @param mipLevel - the mip level to render to
	* @param layer - the array layer to render to
	*/
	_buildDescriptor(renderTarget, clear, clearValue, mipLevel = 0, layer = 0) {
		let restoreList = null;
		if (typeof clear === "boolean") clear = clear ? CLEAR.ALL : CLEAR.NONE;
		const renderTargetSystem = this._renderTargetSystem;
		const gpuRenderTarget = renderTargetSystem.getGpuRenderTarget(renderTarget);
		const colorAttachments = renderTarget.colorAttachments.map((colorAttachment, i) => {
			var _a;
			const colorTexture = colorAttachment.texture;
			const context = colorTexture instanceof CanvasSource ? colorTexture._gpuContext : null;
			let view;
			let resolveTarget;
			let newCanvasFrame = false;
			if (context) {
				if (layer !== 0) throw new Error("[RenderTargetSystem] Rendering to array layers is not supported for canvas targets.");
				const currentTexture = context.getCurrentTexture();
				newCanvasFrame = gpuRenderTarget.canvasTextures[i] !== currentTexture;
				gpuRenderTarget.canvasTextures[i] = currentTexture;
				view = currentTexture.createView(colorAttachment.viewDescriptor);
			} else view = this._renderer.texture.getTextureRenderTargetView(colorAttachment.texture, mipLevel, layer, colorAttachment.viewDescriptor);
			let msaa = null;
			if (colorTexture.antialias) {
				msaa = context ? (_a = gpuRenderTarget.canvasMsaaTextures)[i] ?? (_a[i] = new GpuMsaaTexture(this._renderer, colorTexture)) : this._renderer.texture.getMsaaTexture(colorTexture);
				resolveTarget = view;
				view = msaa.view;
			}
			let loadOp = (clear & CLEAR.COLOR) !== 0 && colorAttachment.loadOp !== "load" ? "clear" : "load";
			const transient = !!msaa?.transient;
			const load = transient && loadOp !== "clear";
			const restore = load && !newCanvasFrame;
			if (load) {
				loadOp = "clear";
				if (restore) (restoreList ?? (restoreList = [])).push(i);
			}
			const baseAttachment = {
				view,
				resolveTarget,
				storeOp: transient ? "discard" : colorAttachment.storeOp ?? "store",
				loadOp
			};
			if (colorTexture.dimension === "3d") baseAttachment.depthSlice = layer;
			if (load) baseAttachment.clearValue = [
				0,
				0,
				0,
				0
			];
			else if (loadOp === "clear") baseAttachment.clearValue = colorAttachment.clearValue ?? clearValue ?? renderTargetSystem.defaultClearColor;
			for (const key in colorAttachment) if (key !== "texture" && key !== "viewDescriptor" && key !== "clearValue" && key !== "loadOp" && key !== "storeOp") baseAttachment[key] = colorAttachment[key];
			return baseAttachment;
		});
		let depthStencilAttachment;
		if (renderTarget.depthStencilAttachment) {
			this._prepareDepthStencil(renderTarget, gpuRenderTarget);
			const attachment = renderTarget.depthStencilAttachment;
			const stencil = attachment.texture.format.includes("stencil");
			const depth = attachment.texture.format.includes("depth");
			const dsStoreOp = gpuRenderTarget.transient ? "discard" : "store";
			const dsLoadOp = gpuRenderTarget.transient ? "clear" : "load";
			depthStencilAttachment = { view: this._renderer.texture.getTextureRenderTargetView(attachment.texture, mipLevel, layer, attachment.viewDescriptor) };
			const depthReadOnly = attachment.depthReadOnly ?? false;
			const stencilReadOnly = attachment.stencilReadOnly ?? depthReadOnly;
			if (stencil && !stencilReadOnly) {
				depthStencilAttachment.stencilLoadOp = clear & CLEAR.STENCIL ? "clear" : attachment.stencilLoadOp ?? dsLoadOp;
				depthStencilAttachment.stencilStoreOp = attachment.stencilStoreOp ?? dsStoreOp;
				if (depthStencilAttachment.stencilLoadOp === "clear") depthStencilAttachment.stencilClearValue = attachment.stencilClearValue ?? 0;
			} else if (stencil && stencilReadOnly) depthStencilAttachment.stencilReadOnly = true;
			if (depth && !depthReadOnly) {
				depthStencilAttachment.depthLoadOp = clear & CLEAR.DEPTH ? "clear" : attachment.depthLoadOp ?? dsLoadOp;
				depthStencilAttachment.depthStoreOp = attachment.depthStoreOp ?? dsStoreOp;
				if (depthStencilAttachment.depthLoadOp === "clear") depthStencilAttachment.depthClearValue = attachment.depthClearValue ?? 1;
			} else if (depth && depthReadOnly) depthStencilAttachment.depthReadOnly = true;
			for (const key in attachment) if (key !== "texture" && key !== "viewDescriptor" && key !== "stencilLoadOp" && key !== "stencilStoreOp" && key !== "stencilClearValue" && key !== "stencilReadOnly" && key !== "depthLoadOp" && key !== "depthStoreOp" && key !== "depthClearValue" && key !== "depthReadOnly") depthStencilAttachment[key] = attachment[key];
		}
		return {
			descriptor: {
				colorAttachments,
				depthStencilAttachment,
				label: renderTarget.label
			},
			restore: restoreList
		};
	}
	clear(renderTarget, clear = true, clearColor, viewport, mipLevel = 0, layer = 0) {
		if (!clear) return;
		const { gpu, encoder } = this._renderer;
		const device = gpu.device;
		if (encoder.commandEncoder === null) {
			const commandEncoder = device.createCommandEncoder();
			const { descriptor, restore } = this._buildDescriptor(renderTarget, clear, clearColor, mipLevel, layer);
			const beginPass = () => commandEncoder.beginRenderPass(descriptor);
			const passEncoder = restore ? this._beginRestoredPass(renderTarget, restore, commandEncoder, beginPass) : beginPass();
			passEncoder.setViewport(viewport.x, viewport.y, viewport.width, viewport.height, 0, 1);
			passEncoder.end();
			const gpuCommands = commandEncoder.finish();
			device.queue.submit([gpuCommands]);
		} else this.startRenderPass(renderTarget, clear, clearColor, viewport, mipLevel, layer);
	}
	initGpuRenderTarget(renderTarget) {
		renderTarget.isRoot = true;
		const gpuRenderTarget = new GpuRenderTarget();
		gpuRenderTarget.transient = !!renderTarget.colorTexture?.antialias && !!renderTarget.colorTexture.transient;
		renderTarget.colorAttachments.forEach((colorAttachment, i) => {
			const colorTexture = colorAttachment.texture;
			if (colorTexture instanceof CanvasSource) {
				const context = colorTexture._gpuContext ?? (colorTexture._gpuContext = colorTexture.resource.getContext("webgpu"));
				const alphaMode = colorTexture.transparent ? "premultiplied" : "opaque";
				const canvasFormat = getCanvasContextFormat(colorTexture.format);
				try {
					context.configure({
						device: this._renderer.gpu.device,
						usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC,
						format: canvasFormat,
						alphaMode,
						...canvasFormat === "rgba16float" ? { toneMapping: { mode: "extended" } } : {}
					});
				} catch (e) {
					console.error(e);
				}
				gpuRenderTarget.contexts[i] = context;
			}
			gpuRenderTarget.msaa || (gpuRenderTarget.msaa = colorTexture.source.antialias);
		});
		if (gpuRenderTarget.msaa) gpuRenderTarget.msaaSamples = 4;
		return gpuRenderTarget;
	}
	/**
	* Sets up a depth/stencil texture for an MSAA target before its GPU texture is created: 4 samples, and
	* the transient usage bit when the user marked the target single-pass. Both are fixed at creation, so this
	* runs when a pass descriptor is built, just before the depth/stencil view is first made.
	* @param renderTarget - the target whose depth/stencil texture to set up
	* @param gpuRenderTarget - its backend target
	*/
	_prepareDepthStencil(renderTarget, gpuRenderTarget) {
		const texture = renderTarget.depthStencilAttachment?.texture;
		if (!texture || !gpuRenderTarget.msaa) return;
		texture.sampleCount = 4;
		texture.transient = gpuRenderTarget.transient;
	}
	destroyGpuRenderTarget(gpuRenderTarget) {
		gpuRenderTarget.contexts.forEach((context) => {
			context.unconfigure();
		});
		gpuRenderTarget.canvasMsaaTextures.forEach((texture) => {
			texture.destroy();
		});
		gpuRenderTarget.msaaBackTextures.forEach((texture) => {
			texture?.destroy();
		});
		gpuRenderTarget.canvasMsaaTextures.length = 0;
		gpuRenderTarget.msaaBackTextures.length = 0;
		gpuRenderTarget.contexts.length = 0;
	}
	ensureDepthStencilTexture(renderTarget) {
		this._prepareDepthStencil(renderTarget, this._renderTargetSystem.getGpuRenderTarget(renderTarget));
	}
	resizeGpuRenderTarget(renderTarget) {
		const gpuRenderTarget = this._renderTargetSystem.getGpuRenderTarget(renderTarget);
		gpuRenderTarget.width = renderTarget.width;
		gpuRenderTarget.height = renderTarget.height;
		if (gpuRenderTarget.msaa) renderTarget.colorAttachments.forEach((colorAttachment, i) => {
			const colorTexture = colorAttachment.texture;
			if (colorTexture instanceof CanvasSource && colorTexture.antialias) {
				gpuRenderTarget.canvasMsaaTextures[i]?.destroy();
				gpuRenderTarget.canvasMsaaTextures[i] = null;
			}
			gpuRenderTarget.msaaBackTextures[i]?.resize(colorTexture.width, colorTexture.height, colorTexture._resolution);
		});
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/renderTarget/GpuRenderTargetSystem.mjs
var GpuRenderTargetSystem = class extends RenderTargetSystem {
	constructor(renderer) {
		super(renderer);
		this.adaptor = new GpuRenderTargetAdaptor();
		this.adaptor.init(renderer, this);
	}
};
/** @ignore */
GpuRenderTargetSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "renderTarget"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/shader/GpuShaderSystem.mjs
var GpuShaderSystem = class {
	constructor() {
		this._gpuProgramData = /* @__PURE__ */ Object.create(null);
	}
	contextChange(gpu) {
		this._gpu = gpu;
		this._gpuProgramData = /* @__PURE__ */ Object.create(null);
	}
	getProgramData(program) {
		return this._gpuProgramData[program._layoutKey] || this._createGPUProgramData(program);
	}
	_createGPUProgramData(program) {
		const device = this._gpu.device;
		const bindGroups = program.gpuLayout.map((group) => device.createBindGroupLayout({ entries: group }));
		const pipelineLayoutDesc = { bindGroupLayouts: bindGroups };
		this._gpuProgramData[program._layoutKey] = {
			bindGroups,
			pipeline: device.createPipelineLayout(pipelineLayoutDesc)
		};
		return this._gpuProgramData[program._layoutKey];
	}
	destroy() {
		this._gpu = null;
		this._gpuProgramData = null;
	}
};
/** @ignore */
GpuShaderSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "shader"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/state/GpuBlendModesToPixi.mjs
var GpuBlendModesToPixi = {};
GpuBlendModesToPixi.normal = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	},
	color: {
		srcFactor: "one",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	}
};
GpuBlendModesToPixi.add = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one",
		operation: "add"
	},
	color: {
		srcFactor: "one",
		dstFactor: "one",
		operation: "add"
	}
};
GpuBlendModesToPixi.multiply = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	},
	color: {
		srcFactor: "dst",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	}
};
GpuBlendModesToPixi.screen = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	},
	color: {
		srcFactor: "one",
		dstFactor: "one-minus-src",
		operation: "add"
	}
};
GpuBlendModesToPixi.overlay = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	},
	color: {
		srcFactor: "one",
		dstFactor: "one-minus-src",
		operation: "add"
	}
};
GpuBlendModesToPixi.none = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	},
	color: {
		srcFactor: "zero",
		dstFactor: "zero",
		operation: "add"
	}
};
GpuBlendModesToPixi["normal-npm"] = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	},
	color: {
		srcFactor: "src-alpha",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	}
};
GpuBlendModesToPixi["add-npm"] = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one",
		operation: "add"
	},
	color: {
		srcFactor: "src-alpha",
		dstFactor: "one",
		operation: "add"
	}
};
GpuBlendModesToPixi["screen-npm"] = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	},
	color: {
		srcFactor: "src-alpha",
		dstFactor: "one-minus-src",
		operation: "add"
	}
};
GpuBlendModesToPixi.erase = {
	alpha: {
		srcFactor: "zero",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	},
	color: {
		srcFactor: "zero",
		dstFactor: "one-minus-src-alpha",
		operation: "add"
	}
};
GpuBlendModesToPixi.min = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one",
		operation: "min"
	},
	color: {
		srcFactor: "one",
		dstFactor: "one",
		operation: "min"
	}
};
GpuBlendModesToPixi.max = {
	alpha: {
		srcFactor: "one",
		dstFactor: "one",
		operation: "max"
	},
	color: {
		srcFactor: "one",
		dstFactor: "one",
		operation: "max"
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/state/GpuStateSystem.mjs
var GpuStateSystem = class {
	constructor() {
		this.defaultState = new State();
		this.defaultState.blend = true;
	}
	contextChange(gpu) {
		this.gpu = gpu;
	}
	/**
	* Gets the blend mode data for the current state
	* @param state - The state to get the blend mode from
	* @param formats - The texture format of each color attachment; one target is created per format
	*/
	getColorTargets(state, formats) {
		const blend = state.blend ? GpuBlendModesToPixi[state.blendMode] || GpuBlendModesToPixi.normal : void 0;
		const targets = [];
		for (let i = 0; i < formats.length; i++) {
			const format = formats[i];
			targets[i] = {
				format,
				writeMask: 0,
				blend: isIntegerFormat(format) ? void 0 : blend
			};
		}
		return targets;
	}
	destroy() {
		this.gpu = null;
	}
};
/** @ignore */
GpuStateSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "state"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/texture/uploaders/gpuUploadBufferImageResource.mjs
var tempRects = [
	new Rectangle(),
	new Rectangle(),
	new Rectangle()
];
var gpuUploadBufferImageResource = {
	type: "image",
	upload(source, gpuTexture, gpu, originZOverride = 0) {
		const resource = source.resource;
		const width = source.pixelWidth | 0;
		const height = source.pixelHeight | 0;
		const depth = source.depthOrArrayLayers;
		const bytesPerPixel = resource.byteLength / (width * height * depth);
		if (depth > 1) {
			gpu.device.queue.writeTexture({
				texture: gpuTexture,
				origin: {
					x: 0,
					y: 0,
					z: originZOverride
				}
			}, resource, {
				offset: 0,
				rowsPerImage: height,
				bytesPerRow: width * bytesPerPixel
			}, {
				width,
				height,
				depthOrArrayLayers: depth
			});
			return;
		}
		const count = getTexelRangeRects(source._updateStart, source._updateEnd, width, height, tempRects);
		for (let i = 0; i < count; i++) {
			const rect = tempRects[i];
			gpu.device.queue.writeTexture({
				texture: gpuTexture,
				origin: {
					x: rect.x,
					y: rect.y,
					z: originZOverride
				}
			}, resource, {
				offset: (rect.y * width + rect.x) * bytesPerPixel,
				rowsPerImage: rect.height,
				bytesPerRow: width * bytesPerPixel
			}, {
				width: rect.width,
				height: rect.height,
				depthOrArrayLayers: 1
			});
		}
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/texture/uploaders/gpuUploadCompressedTextureResource.mjs
var blockDataMap = {
	"bc1-rgba-unorm": {
		blockBytes: 8,
		blockWidth: 4,
		blockHeight: 4
	},
	"bc2-rgba-unorm": {
		blockBytes: 16,
		blockWidth: 4,
		blockHeight: 4
	},
	"bc3-rgba-unorm": {
		blockBytes: 16,
		blockWidth: 4,
		blockHeight: 4
	},
	"bc7-rgba-unorm": {
		blockBytes: 16,
		blockWidth: 4,
		blockHeight: 4
	},
	"etc1-rgb-unorm": {
		blockBytes: 8,
		blockWidth: 4,
		blockHeight: 4
	},
	"etc2-rgba8unorm": {
		blockBytes: 16,
		blockWidth: 4,
		blockHeight: 4
	},
	"astc-4x4-unorm": {
		blockBytes: 16,
		blockWidth: 4,
		blockHeight: 4
	}
};
var defaultBlockData = {
	blockBytes: 4,
	blockWidth: 1,
	blockHeight: 1
};
var gpuUploadCompressedTextureResource = {
	type: "compressed",
	upload(source, gpuTexture, gpu, originZOverride = 0) {
		let mipWidth = source.pixelWidth;
		let mipHeight = source.pixelHeight;
		const blockData = blockDataMap[source.format] || defaultBlockData;
		for (let i = 0; i < source.resource.length; i++) {
			const levelBuffer = source.resource[i];
			const bytesPerRow = Math.ceil(mipWidth / blockData.blockWidth) * blockData.blockBytes;
			gpu.device.queue.writeTexture({
				texture: gpuTexture,
				mipLevel: i,
				origin: {
					x: 0,
					y: 0,
					z: originZOverride
				}
			}, levelBuffer, {
				offset: 0,
				bytesPerRow
			}, {
				width: Math.ceil(mipWidth / blockData.blockWidth) * blockData.blockWidth,
				height: Math.ceil(mipHeight / blockData.blockHeight) * blockData.blockHeight,
				depthOrArrayLayers: 1
			});
			mipWidth = Math.max(mipWidth >> 1, 1);
			mipHeight = Math.max(mipHeight >> 1, 1);
		}
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/texture/uploaders/gpuUploadCubeTextureResource.mjs
var FACE_ORDER = [
	"right",
	"left",
	"top",
	"bottom",
	"front",
	"back"
];
function createGpuUploadCubeTextureResource(uploaders) {
	return {
		type: "cube",
		upload(source, gpuTexture, gpu) {
			const faces = source.faces;
			for (let i = 0; i < FACE_ORDER.length; i++) {
				const face = faces[FACE_ORDER[i]];
				(uploaders[face.uploadMethodId] || uploaders.image).upload(face, gpuTexture, gpu, i);
			}
		}
	};
}
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/texture/uploaders/gpuUploadImageSource.mjs
var gpuUploadImageResource = {
	type: "image",
	upload(source, gpuTexture, gpu, originZOverride = 0) {
		const resource = source.resource;
		if (!resource) return;
		if (globalThis.HTMLImageElement && resource instanceof HTMLImageElement) {
			const canvas = DOMAdapter.get().createCanvas(resource.width, resource.height);
			canvas.getContext("2d").drawImage(resource, 0, 0, resource.width, resource.height);
			source.resource = canvas;
			warn("ImageSource: Image element passed, converting to canvas and replacing resource.");
		}
		const width = Math.min(gpuTexture.width, source.resourceWidth || source.pixelWidth);
		const height = Math.min(gpuTexture.height, source.resourceHeight || source.pixelHeight);
		const premultipliedAlpha = source.alphaMode === "premultiply-alpha-on-upload";
		gpu.device.queue.copyExternalImageToTexture({ source: resource }, {
			texture: gpuTexture,
			origin: {
				x: 0,
				y: 0,
				z: originZOverride
			},
			premultipliedAlpha
		}, {
			width,
			height
		});
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/texture/uploaders/gpuUploadVideoSource.mjs
var gpuUploadVideoResource = {
	type: "video",
	upload(source, gpuTexture, gpu, originZOverride) {
		gpuUploadImageResource.upload(source, gpuTexture, gpu, originZOverride);
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/texture/utils/Gpu3dMipmapGenerator.mjs
var MIPMAP_3D_FORMATS = ["rgba8unorm", "rgba16float"];
var WORKGROUP_SIZE = 4;
function assertMipmap3dTexture(format, storage) {
	if (!storage) throw new Error("[Gpu3dMipmapGenerator] generating mipmaps for a 3D texture needs storage: true.");
	if (!MIPMAP_3D_FORMATS.includes(format)) throw new Error(`[Gpu3dMipmapGenerator] format '${format}' can't be downsampled. Use ${MIPMAP_3D_FORMATS.join(", ")}.`);
}
var Gpu3dMipmapGenerator = class {
	constructor(device) {
		this._pipelines = {};
		this._device = device;
		this._sampler = device.createSampler({
			magFilter: "linear",
			minFilter: "linear"
		});
	}
	_getMipmapPipeline(format) {
		var _a;
		(_a = this._pipelines)[format] ?? (_a[format] = this._device.createComputePipeline({
			layout: "auto",
			compute: {
				module: this._device.createShaderModule({ code: `
                        @group(0) @binding(0) var srcSampler : sampler;
                        @group(0) @binding(1) var src : texture_3d<f32>;
                        @group(0) @binding(2) var dst : texture_storage_3d<${format}, write>;

                        @compute @workgroup_size(${WORKGROUP_SIZE}, ${WORKGROUP_SIZE}, ${WORKGROUP_SIZE})
                        fn main(@builtin(global_invocation_id) gid : vec3<u32>) {
                            let dstSize = textureDimensions(dst);

                            if (gid.x >= dstSize.x || gid.y >= dstSize.y || gid.z >= dstSize.z) {
                                return;
                            }

                            // centre of the 2x2x2 footprint in the previous mip. When a dimension is
                            // odd its last texel, row or slice is never sampled, as in the 2D generator
                            let uv = (vec3<f32>(gid) * 2.0 + 1.0) / vec3<f32>(textureDimensions(src));

                            textureStore(dst, gid, textureSampleLevel(src, srcSampler, uv, 0.0));
                        }
                    ` }),
				entryPoint: "main"
			}
		}));
		return this._pipelines[format];
	}
	/**
	* Fills mip levels 1..n of a 3D texture from level 0.
	* @param texture - a 3D texture with `STORAGE_BINDING` and more than one mip level
	*/
	generateMipmap(texture) {
		if (texture.dimension !== "3d") throw new Error("[Gpu3dMipmapGenerator] generateMipmap expects a 3D texture.");
		if (texture.mipLevelCount < 2) return;
		assertMipmap3dTexture(texture.format, (texture.usage & GPUTextureUsage.STORAGE_BINDING) !== 0);
		const pipeline = this._getMipmapPipeline(texture.format);
		const layout = pipeline.getBindGroupLayout(0);
		const encoder = this._device.createCommandEncoder({ label: "Gpu3dMipmapGenerator" });
		const pass = encoder.beginComputePass();
		pass.setPipeline(pipeline);
		let width = texture.width;
		let height = texture.height;
		let depth = texture.depthOrArrayLayers;
		let srcView = texture.createView({
			dimension: "3d",
			baseMipLevel: 0,
			mipLevelCount: 1
		});
		for (let level = 1; level < texture.mipLevelCount; level++) {
			width = Math.max(1, width >> 1);
			height = Math.max(1, height >> 1);
			depth = Math.max(1, depth >> 1);
			const dstView = texture.createView({
				dimension: "3d",
				baseMipLevel: level,
				mipLevelCount: 1
			});
			pass.setBindGroup(0, this._device.createBindGroup({
				layout,
				entries: [
					{
						binding: 0,
						resource: this._sampler
					},
					{
						binding: 1,
						resource: srcView
					},
					{
						binding: 2,
						resource: dstView
					}
				]
			}));
			pass.dispatchWorkgroups(Math.ceil(width / WORKGROUP_SIZE), Math.ceil(height / WORKGROUP_SIZE), Math.ceil(depth / WORKGROUP_SIZE));
			srcView = dstView;
		}
		pass.end();
		this._device.queue.submit([encoder.finish()]);
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/texture/utils/GpuMipmapGenerator.mjs
var GpuMipmapGenerator = class {
	constructor(device) {
		this._pipelines = {};
		this._device = device;
		this._sampler = device.createSampler({ minFilter: "linear" });
	}
	_getMipmapPipeline(format) {
		let pipeline = this._pipelines[format];
		if (!pipeline) {
			if (!this._mipmapShaderModule) this._mipmapShaderModule = this._device.createShaderModule({ code: `
                        var<private> pos : array<vec2<f32>, 3> = array<vec2<f32>, 3>(
                        vec2<f32>(-1.0, -1.0), vec2<f32>(-1.0, 3.0), vec2<f32>(3.0, -1.0));

                        struct VertexOutput {
                        @builtin(position) position : vec4<f32>,
                        @location(0) texCoord : vec2<f32>,
                        };

                        @vertex
                        fn vertexMain(@builtin(vertex_index) vertexIndex : u32) -> VertexOutput {
                        var output : VertexOutput;
                        output.texCoord = pos[vertexIndex] * vec2<f32>(0.5, -0.5) + vec2<f32>(0.5);
                        output.position = vec4<f32>(pos[vertexIndex], 0.0, 1.0);
                        return output;
                        }

                        @group(0) @binding(0) var imgSampler : sampler;
                        @group(0) @binding(1) var img : texture_2d<f32>;

                        @fragment
                        fn fragmentMain(@location(0) texCoord : vec2<f32>) -> @location(0) vec4<f32> {
                        return textureSample(img, imgSampler, texCoord);
                        }
                    ` });
			pipeline = this._device.createRenderPipeline({
				layout: "auto",
				vertex: {
					module: this._mipmapShaderModule,
					entryPoint: "vertexMain"
				},
				fragment: {
					module: this._mipmapShaderModule,
					entryPoint: "fragmentMain",
					targets: [{ format }]
				}
			});
			this._pipelines[format] = pipeline;
		}
		return pipeline;
	}
	/**
	* Generates mipmaps for the given GPUTexture from the data in level 0.
	* @param {module:External.GPUTexture} texture - Texture to generate mipmaps for.
	* @returns {module:External.GPUTexture} - The originally passed texture
	*/
	generateMipmap(texture) {
		if (texture.dimension === "3d") throw new Error("[GpuMipmapGenerator] a 3D texture uses Gpu3dMipmapGenerator.");
		if (texture.dimension === "1d") throw new Error("Generating mipmaps for 1d textures is currently unsupported!");
		const pipeline = this._getMipmapPipeline(texture.format);
		let mipTexture = texture;
		const arrayLayerCount = texture.depthOrArrayLayers || 1;
		const renderToSource = texture.usage & GPUTextureUsage.RENDER_ATTACHMENT;
		if (!renderToSource) {
			const mipTextureDescriptor = {
				size: {
					width: Math.ceil(texture.width / 2),
					height: Math.ceil(texture.height / 2),
					depthOrArrayLayers: arrayLayerCount
				},
				format: texture.format,
				usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_SRC | GPUTextureUsage.RENDER_ATTACHMENT,
				mipLevelCount: texture.mipLevelCount - 1
			};
			mipTexture = this._device.createTexture(mipTextureDescriptor);
		}
		const commandEncoder = this._device.createCommandEncoder({});
		const bindGroupLayout = pipeline.getBindGroupLayout(0);
		for (let arrayLayer = 0; arrayLayer < arrayLayerCount; ++arrayLayer) {
			let srcView = texture.createView({
				baseMipLevel: 0,
				mipLevelCount: 1,
				dimension: "2d",
				baseArrayLayer: arrayLayer,
				arrayLayerCount: 1
			});
			let dstMipLevel = renderToSource ? 1 : 0;
			for (let i = 1; i < texture.mipLevelCount; ++i) {
				const dstView = mipTexture.createView({
					baseMipLevel: dstMipLevel++,
					mipLevelCount: 1,
					dimension: "2d",
					baseArrayLayer: arrayLayer,
					arrayLayerCount: 1
				});
				const passEncoder = commandEncoder.beginRenderPass({ colorAttachments: [{
					view: dstView,
					storeOp: "store",
					loadOp: "clear",
					clearValue: {
						r: 0,
						g: 0,
						b: 0,
						a: 0
					}
				}] });
				const bindGroup = this._device.createBindGroup({
					layout: bindGroupLayout,
					entries: [{
						binding: 0,
						resource: this._sampler
					}, {
						binding: 1,
						resource: srcView
					}]
				});
				passEncoder.setPipeline(pipeline);
				passEncoder.setBindGroup(0, bindGroup);
				passEncoder.draw(3, 1, 0, 0);
				passEncoder.end();
				srcView = dstView;
			}
		}
		if (!renderToSource) {
			const mipLevelSize = {
				width: Math.ceil(texture.width / 2),
				height: Math.ceil(texture.height / 2),
				depthOrArrayLayers: arrayLayerCount
			};
			for (let i = 1; i < texture.mipLevelCount; ++i) {
				commandEncoder.copyTextureToTexture({
					texture: mipTexture,
					mipLevel: i - 1
				}, {
					texture,
					mipLevel: i
				}, mipLevelSize);
				mipLevelSize.width = Math.ceil(mipLevelSize.width / 2);
				mipLevelSize.height = Math.ceil(mipLevelSize.height / 2);
			}
		}
		this._device.queue.submit([commandEncoder.finish()]);
		if (!renderToSource) mipTexture.destroy();
		return texture;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/texture/GpuTextureSystem.mjs
var GPUTextureGpuData = class {
	constructor(gpuTexture) {
		this.textureView = null;
		this.textureViews = /* @__PURE__ */ Object.create(null);
		/** The samples of an antialiased texture, made on first render into it (see {@link GpuTextureSystem.getMsaaTexture}). */
		this.msaa = null;
		this.gpuTexture = gpuTexture;
	}
	/** Destroys this GPU data instance. */
	destroy() {
		this.gpuTexture.destroy();
		this.msaa?.destroy();
		this.textureView = null;
		this.textureViews = null;
		this.gpuTexture = null;
		this.msaa = null;
	}
};
var SRGB_CAPABLE = /^(rgba8|bgra8|bc[1237]-rgba-|etc2-rgb8|etc2-rgb8a1|etc2-rgba8|astc-\d+x\d+-)unorm$/;
function srgbViewFormat(format) {
	return SRGB_CAPABLE.test(format) ? [`${format}-srgb`] : void 0;
}
function getViewDescriptorKey(viewDescriptor) {
	return `${viewDescriptor.format || ""}.${viewDescriptor.dimension || ""}.${viewDescriptor.aspect || ""}.${viewDescriptor.baseMipLevel || 0}.${viewDescriptor.mipLevelCount || ""}.${viewDescriptor.baseArrayLayer || 0}.${viewDescriptor.arrayLayerCount || ""}`;
}
var _GpuTextureSystem = class _GpuTextureSystem {
	constructor(renderer) {
		this._gpuSamplers = /* @__PURE__ */ Object.create(null);
		this._bindGroupHash = /* @__PURE__ */ Object.create(null);
		this._renderer = renderer;
		renderer.gc.addCollection(this, "_bindGroupHash", "hash");
		this._managedTextures = new GCManagedHash({
			renderer,
			type: "resource",
			onUnload: this.onSourceUnload.bind(this),
			name: "gpuTextureSource"
		});
		const baseUploaders = {
			image: gpuUploadImageResource,
			buffer: gpuUploadBufferImageResource,
			video: gpuUploadVideoResource,
			compressed: gpuUploadCompressedTextureResource,
			..._GpuTextureSystem.uploadExtensions
		};
		this._uploads = {
			...baseUploaders,
			cube: createGpuUploadCubeTextureResource(baseUploaders)
		};
	}
	/**
	* @deprecated since 8.15.0
	*/
	get managedTextures() {
		return Object.values(this._managedTextures.items);
	}
	contextChange(gpu) {
		this._gpu = gpu;
		this._managedTextures.removeAll();
		this._gpuSamplers = /* @__PURE__ */ Object.create(null);
		this._mipmapGenerator = null;
		this._mipmap3dGenerator = null;
	}
	/**
	* Initializes a texture source, if it has already been initialized nothing will happen.
	* @param source - The texture source to initialize.
	* @returns The initialized texture source.
	*/
	initSource(source) {
		return source._gpuData[this._renderer.uid]?.gpuTexture || this._initSource(source);
	}
	_initSource(source) {
		if (source.autoGenerateMipmaps) {
			if (source.dimension === "3d") assertMipmap3dTexture(source.format, source.storage);
			const biggestDimension = Math.max(source.pixelWidth, source.pixelHeight, source.depth);
			source.mipLevelCount = Math.floor(Math.log2(biggestDimension)) + 1;
		}
		let usage;
		let viewFormats;
		if (source.sampleCount > 1) {
			usage = GPUTextureUsage.RENDER_ATTACHMENT;
			if (source.transient) {
				if (this._renderer.device.extensions.transientAttachment) usage |= GPUTextureUsage.TRANSIENT_ATTACHMENT;
			} else if (source.format.includes("depth")) usage |= GPUTextureUsage.TEXTURE_BINDING;
		} else {
			usage = GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST;
			if (source.uploadMethodId !== "compressed") {
				usage |= GPUTextureUsage.RENDER_ATTACHMENT;
				usage |= GPUTextureUsage.COPY_SRC;
			}
			if (source.storage) usage |= GPUTextureUsage.STORAGE_BINDING;
			viewFormats = srgbViewFormat(source.format);
		}
		const blockData = blockDataMap[source.format] || {
			blockBytes: 4,
			blockWidth: 1,
			blockHeight: 1
		};
		const width = Math.ceil(source.pixelWidth / blockData.blockWidth) * blockData.blockWidth;
		const height = Math.ceil(source.pixelHeight / blockData.blockHeight) * blockData.blockHeight;
		const textureDescriptor = {
			label: source.label,
			size: {
				width,
				height,
				depthOrArrayLayers: source.depthOrArrayLayers
			},
			format: source.format,
			viewFormats,
			sampleCount: source.sampleCount,
			mipLevelCount: source.mipLevelCount,
			dimension: source.dimension,
			usage
		};
		const gpuTexture = this._gpu.device.createTexture(textureDescriptor);
		source._gpuData[this._renderer.uid] = new GPUTextureGpuData(gpuTexture);
		if (this._managedTextures.add(source)) {
			source.on("update", this.onSourceUpdate, this);
			source.on("resize", this.onSourceResize, this);
			source.on("updateMipmaps", this.onUpdateMipmaps, this);
		}
		this.onSourceUpdate(source);
		return gpuTexture;
	}
	onSourceUpdate(source) {
		const gpuTexture = this.getGpuSource(source);
		if (!gpuTexture) return;
		if (this._uploads[source.uploadMethodId]) this._uploads[source.uploadMethodId].upload(source, gpuTexture, this._gpu);
		if (source.autoGenerateMipmaps && source.mipLevelCount > 1) this.onUpdateMipmaps(source);
	}
	onUpdateMipmaps(source) {
		const gpuTexture = this.getGpuSource(source);
		if (source.dimension === "3d") {
			this._mipmap3dGenerator ?? (this._mipmap3dGenerator = new Gpu3dMipmapGenerator(this._gpu.device));
			this._mipmap3dGenerator.generateMipmap(gpuTexture);
			return;
		}
		this._mipmapGenerator ?? (this._mipmapGenerator = new GpuMipmapGenerator(this._gpu.device));
		this._mipmapGenerator.generateMipmap(gpuTexture);
	}
	onSourceUnload(source) {
		source.off("update", this.onSourceUpdate, this);
		source.off("resize", this.onSourceResize, this);
		source.off("updateMipmaps", this.onUpdateMipmaps, this);
	}
	onSourceResize(source) {
		source._gcLastUsed = this._renderer.gc.now;
		const gpuData = source._gpuData[this._renderer.uid];
		const gpuTexture = gpuData?.gpuTexture;
		if (!gpuTexture) this.initSource(source);
		else if (gpuTexture.width !== source.pixelWidth || gpuTexture.height !== source.pixelHeight) {
			gpuData.destroy();
			this._bindGroupHash[source.uid] = null;
			source._gpuData[this._renderer.uid] = null;
			this.initSource(source);
		}
	}
	_initSampler(sampler) {
		this._gpuSamplers[sampler._resourceId] = this._gpu.device.createSampler(sampler);
		return this._gpuSamplers[sampler._resourceId];
	}
	getGpuSampler(sampler) {
		return this._gpuSamplers[sampler._resourceId] || this._initSampler(sampler);
	}
	getGpuSource(source) {
		source._gcLastUsed = this._renderer.gc.now;
		return source._gpuData[this._renderer.uid]?.gpuTexture || this.initSource(source);
	}
	/**
	* The multisampled texture an antialiased texture is drawn into, made on first use. It belongs to the
	* texture, so every render target over the texture shares its samples, and it goes with the texture's GPU
	* texture: when the texture is destroyed, unloaded or resized.
	* @param source - the antialiased texture
	* @returns its multisampled texture
	*/
	getMsaaTexture(source) {
		this.getGpuSource(source);
		const gpuData = source._gpuData[this._renderer.uid];
		gpuData.msaa ?? (gpuData.msaa = new GpuMsaaTexture(this._renderer, source));
		return gpuData.msaa;
	}
	/**
	* this returns s bind group for a specific texture, the bind group contains
	* - the texture source
	* - the texture style
	* - the texture matrix
	* This is cached so the bind group should only be created once per texture
	* @param texture - the texture you want the bindgroup for
	* @returns the bind group for the texture
	*/
	getTextureBindGroup(texture) {
		return this._bindGroupHash[texture.uid] || this._createTextureBindGroup(texture);
	}
	_createTextureBindGroup(texture) {
		const source = texture.source;
		this._bindGroupHash[texture.uid] = new BindGroup({
			0: source,
			1: source.style,
			2: new UniformGroup({ uTextureMatrix: {
				type: "mat3x3<f32>",
				value: texture.textureMatrix.mapCoord
			} })
		});
		return this._bindGroupHash[texture.uid];
	}
	getTextureView(texture, viewDescriptor) {
		var _a;
		const source = texture.source;
		source._gcLastUsed = this._renderer.gc.now;
		let gpuData = source._gpuData[this._renderer.uid];
		if (!gpuData) {
			this.initSource(source);
			gpuData = source._gpuData[this._renderer.uid];
		}
		const descriptorKey = viewDescriptor ? getViewDescriptorKey(viewDescriptor) : 0;
		(_a = gpuData.textureViews)[descriptorKey] || (_a[descriptorKey] = gpuData.gpuTexture.createView({
			dimension: source.viewDimension,
			...viewDescriptor
		}));
		return gpuData.textureViews[descriptorKey];
	}
	getTextureRenderTargetView(texture, mipLevel = 0, layer = 0, viewDescriptor) {
		var _a;
		const source = texture.source;
		source._gcLastUsed = this._renderer.gc.now;
		let gpuData = source._gpuData[this._renderer.uid];
		if (!gpuData) {
			this.initSource(source);
			gpuData = source._gpuData[this._renderer.uid];
		}
		const is3D = source.dimension === "3d";
		if (is3D) layer = 0;
		let descriptorKey = layer * (source.mipLevelCount || 1) + mipLevel + 1;
		if (viewDescriptor) descriptorKey = `${descriptorKey}.${getViewDescriptorKey(viewDescriptor)}`;
		(_a = gpuData.textureViews)[descriptorKey] || (_a[descriptorKey] = gpuData.gpuTexture.createView({
			dimension: is3D ? "3d" : "2d",
			baseMipLevel: mipLevel,
			mipLevelCount: 1,
			baseArrayLayer: layer,
			arrayLayerCount: 1,
			...viewDescriptor
		}));
		return gpuData.textureViews[descriptorKey];
	}
	generateCanvas(texture) {
		const renderer = this._renderer;
		const commandEncoder = renderer.gpu.device.createCommandEncoder();
		const canvas = DOMAdapter.get().createCanvas();
		canvas.width = texture.source.pixelWidth;
		canvas.height = texture.source.pixelHeight;
		const context = canvas.getContext("webgpu");
		const sourceFormat = texture.source.format.replace("-srgb", "");
		const format = canvasAllowedFormats[sourceFormat] ? sourceFormat : DOMAdapter.get().getNavigator().gpu.getPreferredCanvasFormat();
		context.configure({
			device: renderer.gpu.device,
			usage: GPUTextureUsage.COPY_DST | GPUTextureUsage.COPY_SRC,
			format,
			alphaMode: "premultiplied"
		});
		commandEncoder.copyTextureToTexture({
			texture: renderer.texture.getGpuSource(texture.source),
			origin: {
				x: 0,
				y: 0
			}
		}, { texture: context.getCurrentTexture() }, {
			width: canvas.width,
			height: canvas.height
		});
		renderer.gpu.device.queue.submit([commandEncoder.finish()]);
		return canvas;
	}
	getPixels(texture) {
		const webGPUCanvas = this.generateCanvas(texture);
		const canvasAndContext = CanvasPool.getOptimalCanvasAndContext(webGPUCanvas.width, webGPUCanvas.height);
		const context = canvasAndContext.context;
		context.drawImage(webGPUCanvas, 0, 0);
		const { width, height } = webGPUCanvas;
		const imageData = context.getImageData(0, 0, width, height);
		const pixels = new Uint8ClampedArray(imageData.data.buffer);
		CanvasPool.returnCanvasAndContext(canvasAndContext);
		return {
			pixels,
			width,
			height
		};
	}
	destroy() {
		this._managedTextures.destroy();
		for (const k of Object.keys(this._bindGroupHash)) {
			const key = Number(k);
			this._bindGroupHash[key]?.destroy();
		}
		this._renderer = null;
		this._gpu = null;
		this._mipmapGenerator = null;
		this._mipmap3dGenerator = null;
		this._gpuSamplers = null;
		this._bindGroupHash = null;
	}
};
/** @ignore */
_GpuTextureSystem.extension = {
	type: [ExtensionType.WebGPUSystem],
	name: "texture"
};
/**
* Optional uploaders registered via {@link ExtensionType.TextureUploaderWebGPU}. Each entry is
* merged into {@link _uploads} at construction time, so import order matters: register the
* extension before creating the renderer.
* @internal
*/
_GpuTextureSystem.uploadExtensions = /* @__PURE__ */ Object.create(null);
var GpuTextureSystem = _GpuTextureSystem;
extensions.handleByMap(ExtensionType.TextureUploaderWebGPU, GpuTextureSystem.uploadExtensions);
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/gpu/AbstractGpuGraphicsAdaptor.mjs
var AbstractGpuGraphicsAdaptor = class {
	constructor() {
		this._maxTextures = 0;
	}
	/**
	* Returns the shader used when the context has no custom shader.
	* @param _renderData - The render data of the context
	*/
	_getShader(_renderData) {
		return this.shader;
	}
	execute(graphicsPipe, renderable) {
		const context = renderable.context;
		const renderer = graphicsPipe.renderer;
		const renderData = this._getRenderData(renderer, context);
		const { batcher, instructions } = renderData;
		const shader = context.customShader || this._getShader(renderData);
		const encoder = renderer.encoder;
		encoder.setGeometry(batcher.geometry, shader.gpuProgram);
		const globalUniformsBindGroup = renderer.globalUniforms.bindGroup;
		encoder.setBindGroup(0, globalUniformsBindGroup, shader.gpuProgram);
		const localBindGroup = renderer.renderPipes.uniformBatch.getUniformBindGroup(shader.resources.localUniforms, true);
		encoder.setBindGroup(2, localBindGroup, shader.gpuProgram);
		const layout = shader.gpuProgram.layout;
		for (let i = 3; i < layout.length; i++) {
			const bindGroup = shader.groups[i];
			if (!layout[i] || !bindGroup) continue;
			for (const key in bindGroup.resources) {
				const resource = bindGroup.resources[key];
				if (resource?.isUniformGroup) renderer.ubo.updateUniformGroup(resource);
			}
			encoder.setBindGroup(i, bindGroup, shader.gpuProgram);
		}
		const batches = instructions.instructions;
		let topology = null;
		for (let i = 0; i < instructions.instructionSize; i++) {
			const batch = batches[i];
			if (batch.topology !== topology) {
				topology = batch.topology;
				encoder.setPipelineFromGeometryProgramAndState(batcher.geometry, shader.gpuProgram, graphicsPipe.state, batch.topology, shader._overrides);
			}
			shader.groups[1] = batch.bindGroup;
			if (!batch.gpuBindGroup) {
				const textureBatch = batch.textures;
				batch.bindGroup = getTextureBatchBindGroup(textureBatch.textures, textureBatch.count, this._maxTextures);
				batch.gpuBindGroup = renderer.bindGroup.getBindGroup(batch.bindGroup, shader.gpuProgram, 1);
			}
			encoder.setBindGroup(1, batch.bindGroup, shader.gpuProgram);
			encoder.renderPassEncoder.drawIndexed(batch.size, 1, batch.start);
		}
	}
	destroy() {
		this.shader.destroy();
		this.shader = null;
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/graphics/gpu/GpuGraphicsAdaptor.mjs
var GpuGraphicsAdaptor = class extends AbstractGpuGraphicsAdaptor {
	contextChange(renderer) {
		const localUniforms = new UniformGroup({
			uTransformMatrix: {
				value: new Matrix(),
				type: "mat3x3<f32>"
			},
			uColor: {
				value: new Float32Array([
					1,
					1,
					1,
					1
				]),
				type: "vec4<f32>"
			},
			uRound: {
				value: 0,
				type: "f32"
			}
		});
		this._maxTextures = renderer.limits.maxBatchableTextures;
		const gpuProgram = compileHighShaderGpuProgram({
			name: "graphics",
			bits: [
				colorBit,
				generateTextureBatchBit(this._maxTextures),
				localUniformBitGroup2,
				roundPixelsBit
			]
		});
		this.shader = new Shader({
			gpuProgram,
			resources: { localUniforms }
		});
	}
	_getRenderData(renderer, context) {
		return renderer.graphicsContext.getContextRenderData(context);
	}
};
/** @ignore */
GpuGraphicsAdaptor.extension = {
	type: [ExtensionType.WebGPUPipesAdaptor],
	name: "graphics"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/scene/mesh/gpu/GpuMeshAdapter.mjs
var GpuMeshAdapter = class {
	init() {
		const gpuProgram = compileHighShaderGpuProgram({
			name: "mesh",
			bits: [
				localUniformBit,
				textureBit,
				roundPixelsBit
			]
		});
		this._shader = new Shader({
			gpuProgram,
			resources: {
				uTexture: Texture.EMPTY._source,
				uSampler: Texture.EMPTY._source.style,
				textureUniforms: { uTextureMatrix: {
					type: "mat3x3<f32>",
					value: new Matrix()
				} }
			}
		});
	}
	execute(meshPipe, mesh) {
		const renderer = meshPipe.renderer;
		let shader = mesh._shader;
		if (!shader) {
			shader = this._shader;
			shader.groups[2] = renderer.texture.getTextureBindGroup(mesh.texture);
		} else if (!shader.gpuProgram) {
			warn("Mesh shader has no gpuProgram", mesh.shader);
			return;
		}
		const gpuProgram = shader.gpuProgram;
		if (gpuProgram.autoAssignGlobalUniforms) shader.groups[0] = renderer.globalUniforms.bindGroup;
		if (gpuProgram.autoAssignLocalUniforms) {
			const localUniforms = meshPipe.localUniforms;
			shader.groups[1] = renderer.renderPipes.uniformBatch.getUniformBindGroup(localUniforms, true);
		}
		renderer.encoder.draw({
			geometry: mesh._geometry,
			shader,
			state: mesh.state
		});
	}
	destroy() {
		this._shader.destroy();
		this._shader = null;
	}
};
/** @ignore */
GpuMeshAdapter.extension = {
	type: [ExtensionType.WebGPUPipesAdaptor],
	name: "mesh"
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/gpu/WebGPURenderer.mjs
var WebGPURenderer_exports = /* @__PURE__ */ __exportAll({ WebGPURenderer: () => WebGPURenderer });
var DefaultWebGPUSystems = [
	...SharedSystems,
	GpuUboSystem,
	GpuEncoderSystem,
	GpuDeviceSystem,
	GpuLimitsSystem,
	GpuBufferSystem,
	GpuTextureSystem,
	GpuRenderTargetSystem,
	GpuShaderSystem,
	GpuStateSystem,
	PipelineSystem,
	GpuColorMaskSystem,
	GpuStencilSystem,
	BindGroupSystem
];
var DefaultWebGPUPipes = [...SharedRenderPipes, GpuUniformBatchPipe];
var DefaultWebGPUAdapters = [
	GpuBatchAdaptor,
	GpuMeshAdapter,
	GpuGraphicsAdaptor
];
var systems = [];
var renderPipes = [];
var renderPipeAdaptors = [];
var loaders = [];
extensions.handleByNamedList(ExtensionType.WebGPUSystem, systems);
extensions.handleByNamedList(ExtensionType.WebGPUPipes, renderPipes);
extensions.handleByNamedList(ExtensionType.WebGPUPipesAdaptor, renderPipeAdaptors);
extensions.handleByNamedList(ExtensionType.WebGPULoader, loaders);
extensions.add(...DefaultWebGPUSystems, ...DefaultWebGPUPipes, ...DefaultWebGPUAdapters);
var WebGPURenderer = class extends AbstractRenderer {
	constructor() {
		const systemConfig = {
			name: "webgpu",
			type: RendererType.WEBGPU,
			systems,
			renderPipes,
			renderPipeAdaptors,
			loaders
		};
		super(systemConfig);
	}
};
// ../../node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/index.mjs
extensions.add(browserExt, webworkerExt);
// ../../packages/renderer/src/pixi.ts
async function createPixiRenderer(container) {
	const app = new Application();
	await app.init({
		preference: "webgl",
		resizeTo: container,
		autoStart: false,
		autoDensity: true,
		resolution: window.devicePixelRatio,
		backgroundAlpha: 0
	});
	container.appendChild(app.canvas);
	let camera = {
		x: 0,
		y: 0,
		zoom: 1
	};
	let reorder = false;
	const textures = /* @__PURE__ */ new Map();
	const drawn = /* @__PURE__ */ new Map();
	const evict = (key) => {
		const entry = textures.get(key);
		if (!entry) return;
		for (const { sprite } of drawn.values()) if (sprite.texture === entry.texture) sprite.texture = Texture.EMPTY;
		entry.texture.destroy(true);
		entry.source.close();
		textures.delete(key);
	};
	return {
		setCamera(next) {
			camera = next;
		},
		upsertItems(items) {
			for (const item of items) {
				const existing = drawn.get(item.key);
				if (existing) {
					reorder ||= existing.item.z !== item.z;
					existing.item = item;
					continue;
				}
				const sprite = new Sprite();
				sprite.anchor.set(.5);
				drawn.set(item.key, {
					item,
					sprite
				});
				reorder = true;
			}
		},
		removeItems(keys) {
			for (const key of keys) {
				drawn.get(key)?.sprite.destroy();
				drawn.delete(key);
			}
		},
		uploadTexture(key, source) {
			evict(key);
			textures.set(key, {
				texture: Texture.from(source),
				source
			});
		},
		evictTexture: evict,
		draw() {
			if (reorder) {
				reorder = false;
				app.stage.removeChildren();
				const ordered = [...drawn.values()].sort((a, b) => stackOrder(a.item, b.item));
				for (const { sprite } of ordered) app.stage.addChild(sprite);
			}
			for (const { item, sprite } of drawn.values()) {
				const texture = textures.get(item.texture)?.texture;
				sprite.visible = texture !== void 0;
				if (!texture) continue;
				const screen = worldToScreen(camera, item);
				sprite.texture = texture;
				sprite.position.set(screen.x, screen.y);
				sprite.scale.set(item.width * camera.zoom / texture.width, item.height * camera.zoom / texture.height);
				sprite.rotation = item.rotation;
			}
			app.render();
		},
		destroy() {
			for (const key of textures.keys()) evict(key);
			app.destroy(true, { children: true });
			drawn.clear();
		}
	};
}
// src/library/use-save-image.ts
var rejected = (reason) => ({
	status: "rejected",
	reason
});
var thumbHashMaxEdge = 100;
async function sha256Of(file) {
	const digest = await crypto.subtle.digest("SHA-256", await file.arrayBuffer());
	const hex = Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0"));
	return Schema.decodeSync(Sha256)(hex.join(""));
}
function drawn(bitmap, width, height) {
	const canvas = new OffscreenCanvas(width, height);
	const context = canvas.getContext("2d");
	context.imageSmoothingQuality = "high";
	context.drawImage(bitmap, 0, 0, width, height);
	return {
		canvas,
		context
	};
}
function thumbHashOf(bitmap) {
	const scale = Math.min(1, thumbHashMaxEdge / Math.max(bitmap.width, bitmap.height));
	const width = Math.max(1, Math.round(bitmap.width * scale));
	const height = Math.max(1, Math.round(bitmap.height * scale));
	const { data } = drawn(bitmap, width, height).context.getImageData(0, 0, width, height);
	return btoa(String.fromCharCode(...rgbaToThumbHash(width, height, data)));
}
/** WebP copies of the image at the given sizes, or none when the browser cannot encode WebP. */
async function variantsOf(bitmap, needed) {
	const variants = await Promise.all(needed.map(async ({ role, size }) => {
		return {
			role,
			size,
			bytes: await drawn(bitmap, size.width, size.height).canvas.convertToBlob({ type: "image/webp" })
		};
	}));
	return variants.every(({ bytes }) => bytes.type === "image/webp") ? variants : [];
}
/**
* Saves one image file into the library, and into the collection when one is given, with a
* thumbnail, a display copy, and a ThumbHash made in the browser. The bytes go straight to R2,
* and only when the library lacks them.
*/
function useSaveImage(collectionId) {
	const prepareUpload = useMutation(refs.public.library.prepareUpload);
	const save = useAction(refs.public.library.save);
	return useCallback((file) => {
		/** Everything that needs the decoded pixels, so the bitmap can be closed before any upload starts. */
		const prepare = async (bitmap) => {
			const sha256 = await sha256Of(file);
			const needed = variantRoles.flatMap((role) => {
				const size = variantSize(bitmap, role);
				return size ? [{
					role,
					size
				}] : [];
			});
			const prepared = await prepareUpload({
				sha256,
				roles: needed.map(({ role }) => role)
			});
			if (Result.isFailure(prepared)) return rejected(prepared.failure._tag);
			const variants = await variantsOf(bitmap, needed.filter(({ role }) => prepared.success.some((upload) => upload.role === role)));
			const bodies = new Map([["original", file], ...variants.map(({ role, bytes }) => [role, bytes])]);
			return {
				uploads: prepared.success.flatMap(({ role, url, headers }) => {
					const body = bodies.get(role);
					return body ? [{
						url,
						headers,
						body
					}] : [];
				}),
				image: {
					sha256,
					fileName: file.name.trim(),
					width: bitmap.width,
					height: bitmap.height,
					thumbHash: thumbHashOf(bitmap),
					variants: Object.fromEntries(variants.map(({ role, size }) => [role, size]))
				}
			};
		};
		const decodeAndSave = async () => {
			const bitmap = await createImageBitmap(file).catch(() => null);
			if (!bitmap) return rejected("UnsupportedImage");
			const prepared = await prepare(bitmap).finally(() => bitmap.close());
			if ("status" in prepared) return prepared;
			const refused = (await Promise.all(prepared.uploads.map(({ url, headers, body }) => fetch(url, {
				method: "PUT",
				body,
				headers: {
					"Content-Type": body.type,
					...headers
				}
			})))).find((response) => !response.ok);
			if (refused) {
				console.error(`R2 answered ${refused.status} to an upload of ${file.name}`);
				return rejected("UploadFailed");
			}
			const saved = await save(collectionId ? {
				...prepared.image,
				collectionId
			} : prepared.image);
			return Result.isFailure(saved) ? rejected(saved.failure._tag) : {
				status: "saved",
				...saved.success
			};
		};
		return decodeAndSave().catch((cause) => {
			console.error(`Saving ${file.name} failed`, cause);
			return rejected("Failed");
		});
	}, [
		prepareUpload,
		save,
		collectionId
	]);
}
// src/library/save-images.tsx
var outcomeText = (outcome) => outcome.status === "rejected" ? `not saved (${outcome.reason})` : outcome.duplicate ? "saved. Your library already had this image, so its bytes were reused." : "saved.";
var carriesFiles = (event) => event.dataTransfer?.types.includes("Files") ?? false;
/**
* Saves picked, pasted, and dropped files into the library, and into the collection when one is
* given. Paste and drop work anywhere on the page while this is shown. With `placeAt`, each saved
* image is placed too.
*/
function SaveImages({ collectionId, placeAt }) {
	const saveImage = useSaveImage(collectionId);
	const [outcomes, setOutcomes] = useState([]);
	const saveAll = useCallback(async (files, at) => {
		const place = placeAt?.(at);
		for (const file of files) {
			const outcome = await saveImage(file);
			setOutcomes((earlier) => [...earlier, {
				fileName: file.name,
				outcome
			}]);
			if (place && outcome.status === "saved") await place(outcome.refId);
		}
	}, [saveImage, placeAt]);
	useEffect(() => {
		let fromThisPage = false;
		const startOwnDrag = () => {
			fromThisPage = true;
		};
		const endOwnDrag = () => {
			fromThisPage = false;
		};
		const takes = (event) => carriesFiles(event) && !fromThisPage;
		const allowDrop = (event) => {
			if (takes(event)) event.preventDefault();
		};
		const saveDropped = (event) => {
			if (!takes(event)) return;
			event.preventDefault();
			saveAll(Array.from(event.dataTransfer.files), {
				x: event.clientX,
				y: event.clientY
			});
		};
		const savePasted = (event) => {
			const files = Array.from(event.clipboardData?.files ?? []);
			const intoField = event.target instanceof Element && event.target.closest("input, textarea, [contenteditable]") !== null;
			if (files.length === 0 || intoField) return;
			event.preventDefault();
			saveAll(files, null);
		};
		document.addEventListener("dragstart", startOwnDrag);
		document.addEventListener("dragend", endOwnDrag);
		document.addEventListener("dragover", allowDrop);
		document.addEventListener("drop", saveDropped);
		document.addEventListener("paste", savePasted);
		return () => {
			document.removeEventListener("dragstart", startOwnDrag);
			document.removeEventListener("dragend", endOwnDrag);
			document.removeEventListener("dragover", allowDrop);
			document.removeEventListener("drop", saveDropped);
			document.removeEventListener("paste", savePasted);
		};
	}, [saveAll]);
	return /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsxs("div", {
		className: "flex max-w-sm flex-col gap-2",
		children: [
			/* @__PURE__ */ jsx(Label, {
				htmlFor: "images",
				children: "Add images"
			}),
			/* @__PURE__ */ jsx(Input, {
				id: "images",
				type: "file",
				accept: "image/*",
				multiple: true,
				onChange: async (event) => {
					const input = event.currentTarget;
					await saveAll(Array.from(input.files ?? []), null);
					input.value = "";
				}
			}),
			/* @__PURE__ */ jsx("p", { children: "Or paste or drop images anywhere on this page." })
		]
	}), /* @__PURE__ */ jsx("ul", {
		role: "status",
		children: outcomes.map(({ fileName, outcome }, index) => /* @__PURE__ */ jsxs("li", {
			"data-outcome": outcome.status,
			children: [
				fileName,
				": ",
				outcomeText(outcome)
			]
		}, index))
	})] });
}
// src/canvas/keymap.ts
/** Every keyboard shortcut of a canvas. "Mod" is Command on macOS and Control elsewhere. */
var keymap = [
	{
		hotkey: "Delete",
		action: "remove"
	},
	{
		hotkey: "Backspace",
		action: "remove"
	},
	{
		hotkey: "Mod+Z",
		action: "undo"
	},
	{
		hotkey: "Mod+Shift+Z",
		action: "redo"
	},
	{
		hotkey: "Control+Y",
		action: "redo"
	},
	{
		hotkey: "Mod+A",
		action: "selectAll"
	},
	{
		hotkey: "Escape",
		action: "clearSelection"
	},
	{
		hotkey: "N",
		action: "addNote"
	},
	{
		hotkey: "Mod+G",
		action: "group"
	},
	{
		hotkey: "Mod+Shift+G",
		action: "ungroup"
	},
	{
		hotkey: "]",
		action: "bringToFront"
	},
	{
		hotkey: "[",
		action: "sendToBack"
	},
	{
		hotkey: "Alt+]",
		action: "bringToFront"
	},
	{
		hotkey: "Alt+[",
		action: "sendToBack"
	}
];
// src/canvas/notes.ts
/** The color each note color name stands for. Each reads on the canvas's light background. */
var noteInk = {
	black: "#1c1917",
	red: "#dc2626",
	orange: "#ea580c",
	green: "#16a34a",
	blue: "#2563eb",
	purple: "#9333ea"
};
/** The type a note is drawn and edited in, at a size of `size` pixels. */
var noteFont = (size) => `500 ${size}px ui-sans-serif, system-ui, sans-serif`;
var measuring;
/** The width of a run of a note's text at scale 1, in world units. */
var measure = (text) => {
	measuring ??= new OffscreenCanvas(1, 1).getContext("2d");
	measuring.font = noteFont(noteType.size);
	return measuring.measureText(text).width;
};
/** The box a note's text needs at scale 1. */
var boxFor = (text) => noteBox(text, measure);
/** A note's text in its color on a transparent background, wrapped to its box. */
function drawNote({ text, color, width, height }) {
	const { padding, lineHeight, size } = noteType;
	const texture = noteTextureSize({
		width,
		height
	});
	const canvas = new OffscreenCanvas(texture.width, texture.height);
	const context = canvas.getContext("2d");
	context.scale(texture.density, texture.density);
	context.font = noteFont(size);
	context.fillStyle = noteInk[color];
	context.textBaseline = "middle";
	wrapNote(text, measure, width - 2 * padding).forEach((line, index) => context.fillText(line, padding, padding + (index + .5) * lineHeight));
	return canvas.transferToImageBitmap();
}
var noteTextureKey = (key) => `note/${key}`;
/**
* Keeps one uploaded texture per note, made again when its text, color, or box changes, and frees
* the texture of a note that left.
*/
function createNoteTextures(renderer) {
	const drawn = /* @__PURE__ */ new Map();
	return { 
	/** Uploads the notes' textures that are missing or out of date, and evicts the rest. */
update(notes) {
		const keys = /* @__PURE__ */ new Set();
		for (const note of notes) {
			keys.add(note.key);
			const version = JSON.stringify([
				note.text,
				note.color,
				note.width,
				note.height
			]);
			if (drawn.get(note.key) === version) continue;
			renderer.uploadTexture(noteTextureKey(note.key), drawNote(note));
			drawn.set(note.key, version);
		}
		for (const key of drawn.keys()) {
			if (keys.has(key)) continue;
			renderer.evictTexture(noteTextureKey(key));
			drawn.delete(key);
		}
	} };
}
// src/canvas/textures.ts
/** At most this many textures of each role stay uploaded. A display texture is up to 16 MB. */
var budgets = {
	thumbnail: 200,
	display: 12
};
var concurrentLoads = 4;
var urlsPerCall = 100;
var retryAfterMs = 2e3;
var longestRetryMs = 3e4;
var textureKey = ({ refId, role }) => `${refId}/${role}`;
/**
* Loads the textures the canvas needs, a few at a time, and keeps each role within its budget by
* evicting the textures needed least recently.
*/
function createTextureLoader(renderer, sign, onChange) {
	const loaded = /* @__PURE__ */ new Map();
	const loading = /* @__PURE__ */ new Map();
	const urls = /* @__PURE__ */ new Map();
	const signing = /* @__PURE__ */ new Map();
	const failed = /* @__PURE__ */ new Map();
	let queue = [];
	let pass = 0;
	let stopped = false;
	const freshUrl = (key) => {
		const signed = urls.get(key);
		return signed && Date.now() - signed.signedAt < usableForMs ? signed.url : void 0;
	};
	/** Signs the URL for `need`, together with the queued needs of its role that lack one. */
	const signFor = (need) => {
		const inFlight = signing.get(textureKey(need));
		if (inFlight) return inFlight;
		const batch = [need, ...queue.filter(({ role }) => role === need.role)].filter((next) => !freshUrl(textureKey(next)) && !signing.has(textureKey(next))).slice(0, urlsPerCall);
		const signedAt = Date.now();
		const call = sign(batch.map(({ refId }) => refId), need.role).then((signed) => {
			for (const { refId, url } of signed) urls.set(textureKey({
				refId,
				role: need.role
			}), {
				url,
				signedAt
			});
		}).finally(() => {
			for (const next of batch) signing.delete(textureKey(next));
		});
		for (const next of batch) signing.set(textureKey(next), call);
		return call;
	};
	const makeRoom = (role) => {
		const ofRole = [...loaded].filter(([, entry]) => entry.role === role);
		const inFlight = [...loading.values()].filter((loadingRole) => loadingRole === role).length;
		if (ofRole.length + inFlight < budgets[role]) return true;
		const [oldest] = ofRole.filter(([, entry]) => entry.lastNeeded < pass).sort(([, a], [, b]) => a.lastNeeded - b.lastNeeded);
		if (!oldest) return false;
		renderer.evictTexture(oldest[0]);
		loaded.delete(oldest[0]);
		onChange();
		return true;
	};
	const load = async (need) => {
		const key = textureKey(need);
		loading.set(key, need.role);
		try {
			if (!freshUrl(key)) await signFor(need);
			const url = freshUrl(key);
			if (!url) throw new Error("no signed URL");
			const response = await fetch(url);
			if (!response.ok) throw new Error(`R2 answered ${response.status}`);
			const bitmap = await createImageBitmap(await response.blob());
			if (stopped) {
				bitmap.close();
				return;
			}
			renderer.uploadTexture(key, bitmap);
			loaded.set(key, {
				role: need.role,
				lastNeeded: pass
			});
			failed.delete(key);
			onChange();
		} catch {
			const attempts = (failed.get(key)?.attempts ?? 0) + 1;
			const wait = Math.min(retryAfterMs * 2 ** (attempts - 1), longestRetryMs);
			failed.set(key, {
				attempts,
				retryAt: Date.now() + wait
			});
			if (!stopped) setTimeout(onChange, wait);
		} finally {
			loading.delete(key);
			if (!stopped) pump();
		}
	};
	const pump = () => {
		while (loading.size < concurrentLoads && queue.length > 0) {
			const need = queue.shift();
			if (makeRoom(need.role)) load(need);
		}
	};
	return {
		/** Sets the textures needed now, most important first. */
		update(needs) {
			pass += 1;
			for (const need of needs) {
				const entry = loaded.get(textureKey(need));
				if (entry) entry.lastNeeded = pass;
			}
			const now = Date.now();
			queue = needs.filter((need) => {
				const key = textureKey(need);
				return !loaded.has(key) && !loading.has(key) && (failed.get(key)?.retryAt ?? 0) <= now;
			});
			pump();
		},
		has: (need) => loaded.has(textureKey(need)),
		stop() {
			stopped = true;
		}
	};
}
// src/canvas/canvas-view.tsx
/** A change list longer than this is replaced by a new snapshot. */
var snapshotAfterChanges = 200;
/** Textures load for items this many screen pixels outside the viewport too. */
var loadMargin = 256;
var toApplyOp = (op) => op.op === "add" ? {
	...op,
	refId: op.refId
} : op;
/**
* Resolves when the store has applied the server's `rev`. The wait is bounded, so a change list
* that never arrives cannot hold up the edits that follow.
*/
var reached = (store, rev) => new Promise((resolve) => {
	if (store.rev() >= rev) return resolve();
	const done = () => {
		clearTimeout(timer);
		stop();
		resolve();
	};
	const stop = store.subscribe(() => {
		if (store.rev() >= rev) done();
	});
	const timer = setTimeout(done, 5e3);
});
var idle = (store) => new Promise((resolve) => {
	if (store.gesture().kind === "idle") return resolve();
	const stop = store.subscribe(() => {
		if (store.gesture().kind !== "idle") return;
		stop();
		resolve();
	});
});
/** The canvas of a set: the collection's, or the whole library's when `collectionId` is absent. */
function CanvasView({ collectionId }) {
	const [store] = useState(createSceneStore);
	const [history] = useState(createHistory);
	const host = useRef(null);
	const outlines = useRef(null);
	const [problem, setProblem] = useState();
	const open = useMutation(refs.public.canvas.open);
	const apply = useMutation(refs.public.canvas.apply);
	const urls = useMutation(refs.public.library.urls);
	const [base, setBase] = useState();
	const [offCanvas, setOffCanvas] = useState(0);
	const snapshotting = useRef(false);
	const takeSnapshot = useCallback(async (placeRemoved = false) => {
		if (snapshotting.current) return;
		snapshotting.current = true;
		try {
			const opened = await open(collectionId === void 0 ? { placeRemoved } : {
				collectionId,
				placeRemoved
			});
			if (Result.isFailure(opened)) {
				setProblem(opened.failure._tag);
				return;
			}
			if (store.loadSnapshot(opened.success)) {
				setBase({
					canvasId: opened.success.canvasId,
					rev: opened.success.rev
				});
				setOffCanvas(opened.success.removed);
				if (placeRemoved && opened.success.placed > 0) history.record(addEntry(opened.success.items.slice(-opened.success.placed).flatMap((item) => item.kind === "image" ? [item] : [])));
			}
		} finally {
			snapshotting.current = false;
		}
	}, [
		collectionId,
		history,
		open,
		store
	]);
	useEffect(() => {
		takeSnapshot();
	}, [takeSnapshot]);
	const changes = useQuery(refs.public.canvas.changes, base ?? "skip");
	useEffect(() => {
		if (!QueryResult.isSuccess(changes)) return;
		store.applyChanges(changes.value);
		if (changes.value.items.length > snapshotAfterChanges) takeSnapshot();
	}, [
		changes,
		store,
		takeSnapshot
	]);
	const latestBase = useRef(base);
	useEffect(() => {
		latestBase.current = base;
	}, [base]);
	/**
	* Saves ops and settles the hold that shows their positions. An edit of more ops than one call
	* takes is sent as several calls, one after the other, and stops at the first that fails.
	*/
	const send = useCallback(async (ops, save) => {
		const canvasId = latestBase.current?.canvasId;
		let rev = null;
		for (const call of canvasId ? callsOf(ops) : []) {
			const result = await apply({
				canvasId,
				ops: call.map(toApplyOp)
			}).catch(() => null);
			rev = result && Result.isSuccess(result) ? result.success : null;
			if (rev === null) break;
		}
		if (rev === null) {
			store.reject(save);
			return null;
		}
		store.acknowledge(save, rev);
		return rev;
	}, [apply, store]);
	const queue = useRef(Promise.resolve());
	/** Runs `save` in turn. It resolves to the rev it wrote, or null when it wrote nothing. */
	const inOrder = useCallback((save) => {
		const turn = queue.current.then(async () => {
			const rev = await save();
			if (rev !== null) await reached(store, rev);
		});
		queue.current = turn.catch(() => void 0);
		return turn;
	}, [store]);
	/** Records an edit for undo and saves it. An edit that is not saved leaves the stack. */
	const edit = useCallback((entry, save, failure) => {
		history.record(entry);
		return inOrder(async () => {
			const rev = await send(entry.redo, save);
			if (rev === null) {
				history.drop(entry);
				setProblem(failure);
			}
			return rev;
		});
	}, [
		history,
		inOrder,
		send
	]);
	const step = useCallback((direction) => {
		if (store.gesture().kind !== "idle") return;
		const entry = direction === "undo" ? history.undo() : history.redo();
		if (!entry) return;
		inOrder(async () => {
			await idle(store);
			const ops = entry[direction];
			const rev = store.applies(ops) ? await send(ops, store.hold(ops)) : null;
			if (rev === null) {
				history.drop(entry);
				setProblem(`That change could not be ${direction === "undo" ? "undone" : "redone"}.`);
			}
			return rev;
		});
	}, [
		history,
		inOrder,
		send,
		store
	]);
	const removeSelection = useCallback(() => {
		if (store.gesture().kind !== "idle") return;
		const selection = store.selection();
		const chosen = store.items().filter((item) => selection.has(item.key));
		if (chosen.length === 0) return;
		store.clearSelection();
		const entry = removalEntry(chosen);
		edit(entry, store.hold(entry.redo), "An image could not be removed.");
	}, [edit, store]);
	const restack = useCallback((to) => {
		if (store.gesture().kind !== "idle") return;
		const entry = store.restack(to);
		if (entry) edit(entry, store.hold(entry.redo), "The order could not be saved.");
	}, [edit, store]);
	const group = useCallback(() => {
		if (store.gesture().kind !== "idle") return;
		const entry = groupEntry(store.selected(), crypto.randomUUID());
		if (entry) edit(entry, store.hold(entry.redo), "The group could not be saved.");
	}, [edit, store]);
	const ungroup = useCallback(() => {
		if (store.gesture().kind !== "idle") return;
		const entry = ungroupEntry(store.selected());
		if (entry) edit(entry, store.hold(entry.redo), "The group could not be removed.");
	}, [edit, store]);
	const [draft, setDraft] = useState(null);
	const [noteColor, setNoteColor] = useState("black");
	const openEditor = useCallback((next) => {
		setDraft(next);
		store.setEditing(next.key);
	}, [store]);
	const addNote = useCallback(() => {
		if (store.gesture().kind !== "idle") return;
		const camera = store.camera();
		const viewport = store.viewport();
		const scale = 1 / camera.zoom;
		const box = boxFor("Note");
		const center = screenToWorld(camera, {
			x: viewport.width / 2,
			y: viewport.height / 2
		});
		openEditor({
			key: crypto.randomUUID(),
			corner: {
				x: center.x - box.width / 2 * scale,
				y: center.y - box.height / 2 * scale
			},
			scale,
			rotation: 0,
			color: noteColor,
			z: zAbove(store.items().map((item) => item.z), 1)[0],
			before: null
		});
	}, [
		noteColor,
		openEditor,
		store
	]);
	const onEditNote = useRef(() => {});
	useEffect(() => {
		onEditNote.current = (key) => {
			const note = store.items().find((item) => item.key === key);
			if (note?.kind !== "note") return;
			openEditor({
				key,
				corner: topLeftOf({
					...note,
					...note.base
				}),
				scale: note.scale,
				rotation: note.rotation,
				color: note.color,
				z: note.z,
				before: { text: note.text }
			});
		};
	}, [openEditor, store]);
	/** Saves the editor's text: a new note, a patch of the text and its box, or a removal when empty. */
	const commitNote = useCallback((text) => {
		if (!draft) return;
		setDraft(null);
		store.setEditing(null);
		if (text === null) return;
		const empty = text.trim() === "";
		if (!draft.before) {
			if (empty) return;
			const box = boxFor(text);
			const add = {
				op: "addNote",
				key: draft.key,
				...centerFrom(draft.corner, box, draft),
				scale: draft.scale,
				rotation: draft.rotation,
				z: draft.z,
				text,
				color: draft.color,
				...box
			};
			const entry = noteEntry(add);
			edit(entry, store.hold(entry.redo), "The note could not be saved.");
			return;
		}
		const note = store.items().find((item) => item.key === draft.key);
		if (note?.kind !== "note" || text === note.text) return;
		if (empty) {
			const entry = removalEntry([note]);
			edit(entry, store.hold(entry.redo), "The note could not be removed.");
			return;
		}
		const box = boxFor(text);
		const center = centerFrom(topLeftOf({
			...note,
			...note.base
		}), box, note);
		const moved = center.x !== note.x || center.y !== note.y;
		const entry = patchEntry([{
			key: note.key,
			text: note.text,
			...note.base,
			...moved ? {
				x: note.x,
				y: note.y
			} : {}
		}], [{
			key: note.key,
			text,
			...box,
			...moved ? center : {}
		}]);
		edit(entry, store.hold(entry.redo), "The note could not be saved.");
	}, [
		draft,
		edit,
		store
	]);
	const recolor = useCallback((color) => {
		setNoteColor(color);
		if (store.gesture().kind !== "idle") return;
		const selection = store.selection();
		const notes = store.items().flatMap((item) => item.kind === "note" && selection.has(item.key) && item.color !== color ? [item] : []);
		if (notes.length === 0) return;
		const entry = patchEntry(notes.map(({ key, color }) => ({
			key,
			color
		})), notes.map(({ key }) => ({
			key,
			color
		})));
		edit(entry, store.hold(entry.redo), "The color could not be saved.");
	}, [edit, store]);
	const actions = {
		addNote,
		remove: removeSelection,
		bringToFront: () => restack("front"),
		sendToBack: () => restack("back"),
		group,
		ungroup,
		undo: () => step("undo"),
		redo: () => step("redo"),
		selectAll: store.selectAll,
		clearSelection: store.clearSelection
	};
	useHotkeys(keymap.map(({ hotkey, action }) => ({
		hotkey,
		callback: actions[action]
	})), { ignoreInputs: true });
	const onDrop = useRef((drop) => store.reject(drop.save));
	useEffect(() => {
		onDrop.current = (drop) => void edit(drop.entry, drop.save, "A change could not be saved.");
	}, [edit]);
	const placeAt = useCallback((at) => {
		const box = host.current.getBoundingClientRect();
		const point = at !== null && at.x >= box.left && at.x <= box.right && at.y >= box.top && at.y <= box.bottom ? {
			x: at.x - box.left,
			y: at.y - box.top
		} : {
			x: box.width / 2,
			y: box.height / 2
		};
		const toWorld = () => screenToWorld(store.camera(), point);
		let start = latestBase.current ? toWorld() : null;
		let placed = 0;
		return async (refId) => {
			start ??= toWorld();
			const x = start.x + placed++ * 440;
			const entry = addEntry([{
				refId,
				x,
				y: start.y
			}]);
			await edit(entry, store.hold(entry.redo), "An image could not be placed.");
		};
	}, [edit, store]);
	useEffect(() => {
		const sign = async (refIds, role) => {
			const result = await urls({
				refIds,
				role
			});
			return Result.isSuccess(result) ? result.success : [];
		};
		return drive(store, host.current, outlines.current, sign, (drop) => onDrop.current(drop), (key) => onEditNote.current(key));
	}, [store, urls]);
	return /* @__PURE__ */ jsxs("div", {
		className: "flex min-h-0 flex-1",
		children: [/* @__PURE__ */ jsx("div", {
			"data-testid": "canvas-panel",
			className: "relative w-80 shrink-0 border-r",
			children: /* @__PURE__ */ jsxs("div", {
				className: "absolute inset-0 flex flex-col gap-2 overflow-y-auto p-3",
				children: [
					/* @__PURE__ */ jsx(SaveImages, {
						collectionId,
						placeAt
					}),
					/* @__PURE__ */ jsx(EditButtons, {
						store,
						history,
						removeLabel: collectionId === void 0 ? "Remove from canvas" : "Remove from collection",
						actions
					}),
					/* @__PURE__ */ jsx(NoteButtons, {
						store,
						color: noteColor,
						addNote,
						recolor
					}),
					/* @__PURE__ */ jsx(GroupButtons, {
						store,
						actions
					}),
					offCanvas > 0 ? /* @__PURE__ */ jsxs("div", {
						className: "flex flex-wrap items-center gap-2",
						children: [/* @__PURE__ */ jsx("p", {
							"data-testid": "off-canvas",
							"data-count": offCanvas,
							children: offCanvas === 1 ? "1 image of the library is not on this canvas." : `${offCanvas} images of the library are not on this canvas.`
						}), /* @__PURE__ */ jsx(Button, {
							variant: "outline",
							size: "sm",
							onClick: () => void inOrder(() => takeSnapshot(true).then(() => null)).catch(() => setProblem("The images could not be put back.")),
							children: "Put them back"
						})]
					}) : null,
					/* @__PURE__ */ jsx(Readout, { store }),
					problem ? /* @__PURE__ */ jsx("p", {
						role: "alert",
						children: problem
					}) : null
				]
			})
		}), /* @__PURE__ */ jsxs("div", {
			className: "relative flex-1 overflow-hidden",
			children: [
				/* @__PURE__ */ jsx("div", {
					ref: host,
					"data-testid": "canvas",
					className: "absolute inset-0 touch-none select-none"
				}),
				/* @__PURE__ */ jsx("div", {
					ref: outlines,
					className: "pointer-events-none absolute inset-0"
				}),
				draft ? /* @__PURE__ */ jsx(NoteEditor, {
					store,
					draft,
					done: commitNote
				}, draft.key) : null
			]
		})]
	});
}
function EditButtons({ store, history, removeLabel, actions }) {
	const { selected } = useSyncExternalStore(store.subscribe, store.summary);
	const { canUndo, canRedo } = useSyncExternalStore(history.subscribe, history.summary);
	return /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsxs("div", {
		className: "flex flex-wrap gap-2",
		children: [
			/* @__PURE__ */ jsx(Button, {
				variant: "outline",
				size: "sm",
				disabled: selected === 0,
				onClick: actions.remove,
				children: removeLabel
			}),
			/* @__PURE__ */ jsx(Button, {
				variant: "outline",
				size: "sm",
				disabled: !canUndo,
				onClick: actions.undo,
				children: "Undo"
			}),
			/* @__PURE__ */ jsx(Button, {
				variant: "outline",
				size: "sm",
				disabled: !canRedo,
				onClick: actions.redo,
				children: "Redo"
			})
		]
	}), /* @__PURE__ */ jsxs("div", {
		className: "flex flex-wrap gap-2",
		children: [/* @__PURE__ */ jsx(Button, {
			variant: "outline",
			size: "sm",
			disabled: selected === 0,
			onClick: actions.bringToFront,
			children: "Bring to front"
		}), /* @__PURE__ */ jsx(Button, {
			variant: "outline",
			size: "sm",
			disabled: selected === 0,
			onClick: actions.sendToBack,
			children: "Send to back"
		})]
	})] });
}
function GroupButtons({ store, actions }) {
	const canGroup = useSyncExternalStore(store.subscribe, () => groupEntry(store.selected(), "") !== null);
	const canUngroup = useSyncExternalStore(store.subscribe, () => store.selected().some((item) => item.group));
	return /* @__PURE__ */ jsxs("div", {
		className: "flex flex-wrap gap-2",
		children: [/* @__PURE__ */ jsx(Button, {
			variant: "outline",
			size: "sm",
			disabled: !canGroup,
			onClick: actions.group,
			children: "Group"
		}), /* @__PURE__ */ jsx(Button, {
			variant: "outline",
			size: "sm",
			disabled: !canUngroup,
			onClick: actions.ungroup,
			children: "Ungroup"
		})]
	});
}
/** The one color the selected notes share, or "" when none is selected or they differ. */
var selectedColor = (store) => {
	const selection = store.selection();
	const colors = new Set(store.items().flatMap((item) => item.kind === "note" && selection.has(item.key) ? [item.color] : []));
	return colors.size === 1 ? [...colors][0] : "";
};
function NoteButtons({ store, color, addNote, recolor }) {
	const shared = useSyncExternalStore(store.subscribe, () => selectedColor(store));
	return /* @__PURE__ */ jsxs("div", {
		className: "flex flex-wrap gap-2",
		children: [/* @__PURE__ */ jsx(Button, {
			variant: "outline",
			size: "sm",
			onClick: addNote,
			children: "Add note"
		}), /* @__PURE__ */ jsx(NativeSelect, {
			size: "sm",
			"aria-label": "Note color",
			value: shared || color,
			onChange: (event) => recolor(event.target.value),
			children: noteColors.map((name) => /* @__PURE__ */ jsx(NativeSelectOption, {
				value: name,
				children: name[0].toUpperCase() + name.slice(1)
			}, name))
		})]
	});
}
/**
* A textarea over a note, at its place, size, and turn, in its type and color. It grows with the
* text from the note's top-left corner. Leaving it or Mod+Enter saves, and Escape discards.
*/
function NoteEditor({ store, draft, done }) {
	const { camera } = useSyncExternalStore(store.subscribe, store.summary);
	const [text, setText] = useState(draft.before?.text ?? "");
	const field = useRef(null);
	const finished = useRef(false);
	const finish = (value) => {
		if (finished.current) return;
		finished.current = true;
		done(value);
	};
	useEffect(() => {
		const element = field.current;
		element.focus();
		element.setSelectionRange(element.value.length, element.value.length);
	}, []);
	const box = boxFor(text === "" ? "Note" : text);
	const unit = draft.scale * camera.zoom;
	const corner = worldToScreen(camera, draft.corner);
	return /* @__PURE__ */ jsx("textarea", {
		ref: field,
		"aria-label": "Note",
		value: text,
		placeholder: "Note",
		maxLength: maxNoteText,
		onChange: (event) => setText(event.target.value),
		onBlur: () => finish(text),
		onKeyDown: (event) => {
			if (event.key === "Escape") {
				event.preventDefault();
				finish(null);
			} else if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
				event.preventDefault();
				finish(text);
			}
		},
		className: "absolute resize-none overflow-hidden bg-transparent outline outline-primary",
		style: {
			left: corner.x,
			top: corner.y,
			width: (box.width + noteType.size / 4) * unit,
			height: box.height * unit,
			padding: noteType.padding * unit,
			font: noteFont(noteType.size * unit),
			lineHeight: `${noteType.lineHeight * unit}px`,
			color: noteInk[draft.color],
			transform: `rotate(${draft.rotation}rad)`,
			transformOrigin: "0 0"
		}
	});
}
function Readout({ store }) {
	const { items, selected, camera } = useSyncExternalStore(store.subscribe, store.summary);
	return /* @__PURE__ */ jsxs("p", {
		"data-testid": "canvas-readout",
		"data-items": items,
		"data-zoom": camera.zoom * 100,
		"data-camera-x": camera.x,
		"data-camera-y": camera.y,
		"data-selected": selected,
		children: [
			items,
			" items, ",
			Math.round(camera.zoom * 100),
			"%, at ",
			Math.round(camera.x),
			",",
			" ",
			Math.round(camera.y),
			", ",
			selected,
			" selected"
		]
	});
}
var typing = (target) => target instanceof HTMLElement && (target.isContentEditable || target.matches("input, textarea, select, button"));
/** Wires input, textures, and drawing to the store. Draws once per animation frame after a change. */
function drive(store, host, outlines, sign, save, editNote) {
	let renderer;
	let textures;
	let noteTextures;
	let frame = 0;
	let disposed = false;
	let spaceHeld = false;
	let pointerId = null;
	const drawn = /* @__PURE__ */ new Map();
	const requestDraw = () => {
		if (!frame && !disposed) frame = requestAnimationFrame(draw);
	};
	const textureFor = (item, wanted) => {
		const display = {
			refId: item.refId,
			role: "display"
		};
		const thumbnail = {
			refId: item.refId,
			role: "thumbnail"
		};
		if (wanted === "display" && textures.has(display)) return display;
		if (textures.has(thumbnail) || !textures.has(display)) return thumbnail;
		return display;
	};
	function draw() {
		frame = 0;
		if (!renderer || !textures || !noteTextures) return;
		const camera = store.camera();
		const viewport = store.viewport();
		const items = store.items();
		const images = items.flatMap((item) => item.kind === "image" ? [item] : []);
		noteTextures.update(items.flatMap((item) => item.kind === "note" ? [{
			...item,
			...item.base
		}] : []));
		const editing = store.editing();
		const roles = new Map(itemsInView(images, camera, viewport, loadMargin).map((item) => [item.key, imageRole(item, camera.zoom * devicePixelRatio)]));
		const byKey = new Map(items.map((item) => [item.key, item]));
		const imageByKey = new Map(images.map((item) => [item.key, item]));
		const near = [...roles].map(([key, role]) => ({
			refId: imageByKey.get(key).refId,
			role
		}));
		textures.update([...near.map(({ refId }) => ({
			refId,
			role: "thumbnail"
		})), ...near.filter(({ role }) => role === "display")]);
		const visible = new Set(itemsInView(items, camera, viewport, 0).map(({ key }) => key));
		let thumbnails = 0;
		const displays = [];
		const changed = [];
		for (const item of items) {
			const need = item.kind === "image" ? textureFor(item, roles.get(item.key) ?? "thumbnail") : null;
			if (need && visible.has(item.key) && textures.has(need)) {
				if (need.role === "display") displays.push(item.key);
				else thumbnails += 1;
			}
			const next = {
				key: item.key,
				texture: need ? textureKey(need) : item.key === editing ? "" : noteTextureKey(item.key),
				x: item.x,
				y: item.y,
				width: item.width,
				height: item.height,
				rotation: item.rotation,
				z: item.z
			};
			const before = drawn.get(item.key);
			if (!before || Object.keys(next).some((field) => before[field] !== next[field])) {
				drawn.set(item.key, next);
				changed.push(next);
			}
		}
		const gone = [...drawn.keys()].filter((key) => !byKey.has(key));
		for (const key of gone) drawn.delete(key);
		renderer.removeItems(gone);
		renderer.upsertItems(changed);
		renderer.setCamera(camera);
		renderer.draw();
		host.dataset.shownThumbnails = String(thumbnails);
		host.dataset.displayKeys = displays.join(" ");
		drawOutlines(outlines, store, byKey);
		drawFrame(outlines, store);
		drawMarquee(outlines, store);
	}
	createPixiRenderer(host).then((created) => {
		if (disposed) {
			created.destroy();
			return;
		}
		renderer = created;
		textures = createTextureLoader(created, sign, requestDraw);
		noteTextures = createNoteTextures(created);
		requestDraw();
	});
	const unsubscribe = store.subscribe(requestDraw);
	const resize = new ResizeObserver(() => store.setViewport({
		width: host.clientWidth,
		height: host.clientHeight
	}));
	resize.observe(host);
	const at = (event) => {
		const box = host.getBoundingClientRect();
		return {
			x: event.clientX - box.left,
			y: event.clientY - box.top
		};
	};
	const onPointerDown = (event) => {
		if (pointerId !== null) return;
		const grip = event.target instanceof HTMLElement ? event.target.dataset.handle : void 0;
		if (event.button === 1 || event.button === 0 && spaceHeld) {
			event.preventDefault();
			store.startPan(at(event));
		} else if (event.button === 0 && isGrip(grip)) store.grab(grip, at(event));
		else if (event.button === 0) store.press(at(event), event.shiftKey);
		else return;
		pointerId = event.pointerId;
		host.setPointerCapture(event.pointerId);
	};
	const onPointerMove = (event) => {
		if (event.pointerId === pointerId) store.move(at(event), event.shiftKey);
	};
	const endGesture = () => {
		if (pointerId === null) return;
		const ended = pointerId;
		pointerId = null;
		if (host.hasPointerCapture(ended)) host.releasePointerCapture(ended);
		const drop = store.release();
		if (drop) save(drop);
	};
	const onPointerUp = (event) => {
		if (event.pointerId === pointerId) endGesture();
	};
	const onDoubleClick = (event) => {
		const hit = topmostAt(store.items(), screenToWorld(store.camera(), at(event)));
		if (hit?.kind === "note") editNote(hit.key);
	};
	const onWheel = (event) => {
		event.preventDefault();
		const perUnit = [
			1,
			16,
			host.clientHeight
		][event.deltaMode] ?? 1;
		const delta = {
			x: event.deltaX * perUnit,
			y: event.deltaY * perUnit
		};
		if (event.ctrlKey) store.zoom(at(event), Math.exp(-delta.y / 200));
		else store.scroll(delta);
	};
	const setSpace = (held) => {
		spaceHeld = held;
		host.style.cursor = held ? "grab" : "";
	};
	const onKeyDown = (event) => {
		if (event.code !== "Space" || typing(event.target)) return;
		event.preventDefault();
		setSpace(true);
	};
	const onKeyUp = (event) => {
		if (event.code === "Space") setSpace(false);
	};
	const onBlur = () => {
		setSpace(false);
		endGesture();
	};
	host.addEventListener("pointerdown", onPointerDown);
	outlines.addEventListener("pointerdown", onPointerDown);
	host.addEventListener("pointermove", onPointerMove);
	host.addEventListener("pointerup", onPointerUp);
	host.addEventListener("pointercancel", onPointerUp);
	host.addEventListener("lostpointercapture", onPointerUp);
	host.addEventListener("dblclick", onDoubleClick);
	host.addEventListener("wheel", onWheel, { passive: false });
	window.addEventListener("keydown", onKeyDown);
	window.addEventListener("keyup", onKeyUp);
	window.addEventListener("blur", onBlur);
	return () => {
		disposed = true;
		cancelAnimationFrame(frame);
		unsubscribe();
		resize.disconnect();
		host.removeEventListener("pointerdown", onPointerDown);
		outlines.removeEventListener("pointerdown", onPointerDown);
		host.removeEventListener("pointermove", onPointerMove);
		host.removeEventListener("pointerup", onPointerUp);
		host.removeEventListener("pointercancel", onPointerUp);
		host.removeEventListener("lostpointercapture", onPointerUp);
		host.removeEventListener("dblclick", onDoubleClick);
		host.removeEventListener("wheel", onWheel);
		window.removeEventListener("keydown", onKeyDown);
		window.removeEventListener("keyup", onKeyUp);
		window.removeEventListener("blur", onBlur);
		textures?.stop();
		renderer?.destroy();
	};
}
/** Keeps one outline element per selected item over its screen rectangle. */
function drawOutlines(layer, store, byKey) {
	const camera = store.camera();
	const selection = store.selection();
	for (const element of layer.querySelectorAll("[data-outline-key]")) if (!selection.has(element.dataset.outlineKey)) element.remove();
	for (const key of selection) {
		const item = byKey.get(key);
		if (!item) continue;
		let element = layer.querySelector(`[data-outline-key="${CSS.escape(key)}"]`);
		if (!element) {
			element = document.createElement("div");
			element.dataset.outlineKey = key;
			element.className = "absolute border-2 border-primary";
			layer.appendChild(element);
		}
		place(element, camera, item);
	}
}
var isGrip = (name) => name === "rotate" || name !== void 0 && Object.hasOwn(handles, name);
/** Puts an element over a turned world rectangle on screen. */
var place = (element, camera, rect) => {
	const center = worldToScreen(camera, rect);
	const width = rect.width * camera.zoom;
	const height = rect.height * camera.zoom;
	element.style.left = `${center.x - width / 2}px`;
	element.style.top = `${center.y - height / 2}px`;
	element.style.width = `${width}px`;
	element.style.height = `${height}px`;
	element.style.transform = `rotate(${rect.rotation}rad)`;
};
var grip = (name, left, top) => {
	const element = document.createElement("div");
	element.dataset.handle = name;
	element.className = "pointer-events-auto absolute size-2.5 -translate-1/2 rounded-full border border-primary bg-background";
	element.style.left = left;
	element.style.top = top;
	return element;
};
/**
* Keeps the selection's frame over it, with a resize handle on each corner and edge and the rotate
* handle above the top edge. The handles are screen pixels in size, so they keep it at every zoom.
*/
function drawFrame(layer, store) {
	const frame = store.frame();
	let element = layer.querySelector("[data-frame]");
	if (!frame) {
		element?.remove();
		return;
	}
	if (!element) {
		element = document.createElement("div");
		element.dataset.frame = "";
		element.className = "absolute outline outline-primary";
		for (const [name, { x, y }] of Object.entries(handles)) element.append(grip(name, `${(x + 1) * 50}%`, `${(y + 1) * 50}%`));
		element.append(grip("rotate", "50%", "-24px"));
		layer.append(element);
	}
	place(element, store.camera(), frame);
}
/** Keeps the marquee's rectangle from its press to the pointer while a marquee has moved. */
function drawMarquee(layer, store) {
	const gesture = store.gesture();
	let element = layer.querySelector("[data-marquee]");
	if (gesture.kind !== "marquee" || !gesture.moved) {
		element?.remove();
		return;
	}
	if (!element) {
		element = document.createElement("div");
		element.dataset.marquee = "";
		element.className = "absolute border border-primary";
		layer.append(element);
	}
	const from = worldToScreen(store.camera(), gesture.fromWorld);
	element.style.left = `${Math.min(from.x, gesture.pointer.x)}px`;
	element.style.top = `${Math.min(from.y, gesture.pointer.y)}px`;
	element.style.width = `${Math.abs(from.x - gesture.pointer.x)}px`;
	element.style.height = `${Math.abs(from.y - gesture.pointer.y)}px`;
}
// src/library/filters.tsx
var isFiltered = ({ q, tag }) => q !== void 0 || tag !== void 0;
/** The Search field and the Tag select above a gallery. Both write to the page's URL. */
function GalleryFilters(filters) {
	const { q, tag } = filters;
	const navigate = useNavigate();
	const known = useQuery(refs.public.ref.tags, {});
	const [text, setText] = useState(q ?? "");
	const setFilter = (key, value) => void navigate({
		to: ".",
		search: ({ [key]: _, ...rest }) => value === "" ? rest : {
			...rest,
			[key]: value
		},
		replace: isFiltered(filters)
	});
	const written = useRef(q);
	const search = useDebouncer((value) => {
		written.current = value === "" ? void 0 : value;
		setFilter("q", value);
	}, { wait: 300 });
	useEffect(() => {
		if (q === written.current) return;
		written.current = q;
		search.cancel();
		setText(q ?? "");
	}, [q, search]);
	const tags = QueryResult.isSuccess(known) ? known.value : [];
	return /* @__PURE__ */ jsxs("div", {
		className: "flex flex-wrap items-end gap-3",
		children: [
			/* @__PURE__ */ jsxs("div", {
				className: "flex flex-col gap-2",
				children: [/* @__PURE__ */ jsx(Label, {
					htmlFor: "search",
					children: "Search"
				}), /* @__PURE__ */ jsx(Input, {
					id: "search",
					type: "search",
					maxLength: 200,
					value: text,
					onChange: (event) => {
						setText(event.currentTarget.value);
						search.maybeExecute(event.currentTarget.value.trim());
					}
				})]
			}),
			/* @__PURE__ */ jsxs("div", {
				className: "flex flex-col gap-2",
				children: [/* @__PURE__ */ jsx(Label, {
					htmlFor: "tag",
					children: "Tag"
				}), /* @__PURE__ */ jsxs(NativeSelect, {
					id: "tag",
					value: tag ?? "",
					onChange: (event) => setFilter("tag", event.currentTarget.value),
					children: [/* @__PURE__ */ jsx(NativeSelectOption, {
						value: "",
						children: "All tags"
					}), (tag === void 0 || tags.includes(tag) ? tags : [tag, ...tags]).map((name) => /* @__PURE__ */ jsx(NativeSelectOption, {
						value: name,
						children: name
					}, name))]
				})]
			}),
			isFiltered(filters) ? /* @__PURE__ */ jsx(Link, {
				to: ".",
				search: ({ view }) => view === void 0 ? {} : { view },
				className: "underline",
				children: "Clear filters"
			}) : null
		]
	});
}
/** The images of a set that match its filters, at most 200 of them. */
function FilteredGallery({ filters, collectionId, action }) {
	const result = useQuery(refs.public.library.filter, {
		...filters,
		...collectionId === void 0 ? {} : { collectionId }
	});
	return /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx(Cards, {
		items: QueryResult.isSuccess(result) ? result.value.items : [],
		action
	}), QueryResult.match(result, {
		onLoading: () => /* @__PURE__ */ jsx("p", { children: "Loading…" }),
		onFailure: (error) => /* @__PURE__ */ jsx("p", {
			role: "alert",
			children: error._tag
		}),
		onSuccess: ({ items, more }) => items.length === 0 ? /* @__PURE__ */ jsx("p", { children: "No images match." }) : more ? /* @__PURE__ */ jsxs("p", { children: [
			"Showing the first ",
			items.length,
			" matches."
		] }) : null
	})] });
}
export { SaveImages as a, CanvasView as i, GalleryFilters as n, NativeSelect as o, isFiltered as r, NativeSelectOption as s, FilteredGallery as t };
