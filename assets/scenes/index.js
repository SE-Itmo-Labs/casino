const loaders = {
    slots: () => import("./slots.js"),
    roulette: () => import("./roulette.js"),
};

class CasinoScene extends HTMLElement {
    static observedAttributes = ["data-frame"];

    generation = 0;
    request = 0;

    async connectedCallback() {
        const generation = ++this.generation;
        const load = loaders[this.dataset.scene];
        if (!load) return;
        try {
            const canvas = document.createElement("canvas");
            const context = canvas.getContext("webgl2", { antialias: true, alpha: false });
            if (!context) {
                this.fail();
                return;
            }
            this.context = context;
            const [{ build }, { THREE, disposeScene }] = await Promise.all([load(), import("./studio.js")]);
            if (generation !== this.generation || !this.isConnected) return;

            const renderer = new THREE.WebGLRenderer({ canvas, context });
            this.renderer = renderer;
            this.disposeScene = disposeScene;
            renderer.outputColorSpace = THREE.SRGBColorSpace;
            renderer.toneMapping = THREE.ACESFilmicToneMapping;
            renderer.toneMappingExposure = 1.13;
            this.model = build(this.readFrame());
            this.append(canvas);

            this.observer = new ResizeObserver(() => this.resize());
            this.observer.observe(this);
            this.media = window.matchMedia("(prefers-reduced-motion: reduce)");
            this.media.addEventListener("change", this.update);
            canvas.addEventListener("webglcontextlost", this.contextLost);
            this.update();
            this.resize();
        } catch {
            if (generation === this.generation) this.fail();
        }
    }

    disconnectedCallback() {
        this.generation += 1;
        this.release();
    }

    attributeChangedCallback() {
        this.update();
    }

    readFrame() {
        return JSON.parse(this.dataset.frame || "{}");
    }

    update = () => {
        if (!this.model) return;
        const state = this.readFrame();
        if (this.media?.matches) state.motion = false;
        this.model.update(state);
        this.renderSoon();
    };

    resize() {
        const { width, height } = this.getBoundingClientRect();
        if (!width || !height || !this.model) return;
        const ratio = Math.min(window.devicePixelRatio || 1, 1.65, Math.sqrt(1400000 / (width * height)));
        this.renderer.setPixelRatio(ratio);
        this.renderer.setSize(width, height, false);
        this.model.camera.aspect = width / height;
        this.model.camera.zoom = Math.min(1, (width / height) / 1.13);
        this.model.camera.updateProjectionMatrix();
        this.renderSoon();
    }

    renderSoon() {
        if (this.request || !this.model) return;
        this.request = requestAnimationFrame(() => {
            this.request = 0;
            if (!this.model) return;
            try {
                const state = this.model.frame(window.performance?.now() ?? Date.now());
                this.renderer.render(this.model.scene, this.model.camera);
                delete this.dataset.failed;
                this.dataset.ready = "";
                if (state.phase) this.dataset.phase = state.phase;
                else delete this.dataset.phase;
                if (state.active) this.renderSoon();
            } catch {
                this.fail();
            }
        });
    }

    contextLost = (event) => {
        event.preventDefault();
        this.fail();
    };

    fail() {
        this.release();
        this.dataset.failed = "";
    }

    release() {
        if (this.request) cancelAnimationFrame(this.request);
        this.request = 0;
        this.observer?.disconnect();
        this.media?.removeEventListener("change", this.update);
        const renderer = this.renderer;
        if (renderer) {
            renderer.domElement.removeEventListener("webglcontextlost", this.contextLost);
            if (this.model) this.disposeScene(this.model.scene);
            renderer.dispose();
            renderer.forceContextLoss();
            renderer.domElement.remove();
        } else {
            this.context?.getExtension("WEBGL_lose_context")?.loseContext();
        }
        this.context = null;
        this.renderer = null;
        this.model = null;
        delete this.dataset.ready;
        delete this.dataset.phase;
    }
}

customElements.define("casino-scene", CasinoScene);
