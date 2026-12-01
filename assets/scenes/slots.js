import {
    THREE, TAU, clamp, grainTexture, makeBurst, makeStudio, mesh, mix, paintTexture, plate,
    smooth, standard, wrap,
} from "./studio.js";

const GLYPHS = ["7", "🍓", "🍇", "🍒", "🍋"];
const STREET = [-1.34, 0, 1.34];
const symbolAngle = (symbol) => (symbol + .5) * TAU / GLYPHS.length - .13;

function reelTexture() {
    return paintTexture(1200, 320, (ctx, width, height) => {
        const paper = ctx.createLinearGradient(0, 0, 0, height);
        paper.addColorStop(0, "#c8a576");
        paper.addColorStop(.21, "#fff0cd");
        paper.addColorStop(.78, "#fff4d8");
        paper.addColorStop(1, "#bf9b6c");
        ctx.fillStyle = paper;
        ctx.fillRect(0, 0, width, height);
        ctx.strokeStyle = "#bd9968";
        ctx.lineWidth = 3;
        const segment = width / GLYPHS.length;
        for (let index = 0; index < GLYPHS.length; index += 1) {
            ctx.beginPath();
            ctx.moveTo(index * segment, 0);
            ctx.lineTo(index * segment, height);
            ctx.stroke();
            ctx.save();
            ctx.translate((index + .5) * segment, height / 2);
            ctx.rotate(Math.PI / 2);
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            ctx.fillStyle = "#a42630";
            ctx.font = index === 0
                ? "italic bold 211px Georgia, serif"
                : '164px "Apple Color Emoji", "Segoe UI Emoji", "Noto Color Emoji", sans-serif';
            ctx.shadowColor = "#6b331b65";
            ctx.shadowOffsetY = 3;
            ctx.shadowBlur = 7;
            ctx.fillText(GLYPHS[index], 0, index === 0 ? 8 : 4);
            ctx.restore();
        }
    });
}

function marqueeTexture(jackpot) {
    return paintTexture(1024, 240, (ctx, width, height) => {
        const gold = ctx.createLinearGradient(0, 0, 0, height);
        gold.addColorStop(0, "#fff0c1");
        gold.addColorStop(.54, "#ffc65e");
        gold.addColorStop(1, "#cb7422");
        const enamel = ctx.createLinearGradient(0, 0, 0, height);
        enamel.addColorStop(0, jackpot ? "#694515" : "#254936");
        enamel.addColorStop(1, "#0b1510");
        ctx.fillStyle = enamel;
        ctx.fillRect(0, 0, width, height);
        ctx.strokeStyle = "#e9c381";
        ctx.lineWidth = 5;
        ctx.strokeRect(12, 12, width - 24, height - 24);
        ctx.strokeStyle = "#8c6740";
        ctx.lineWidth = 2;
        ctx.strokeRect(22, 22, width - 44, height - 44);
        ctx.textAlign = "center";
        ctx.textBaseline = "middle";
        ctx.shadowColor = jackpot ? "#f8b23c" : "#0a110c";
        ctx.shadowBlur = jackpot ? 34 : 18;
        ctx.fillStyle = gold;
        ctx.font = jackpot ? "700 119px Georgia, serif" : "700 109px Georgia, serif";
        ctx.fillText(jackpot ? "JACKPOT" : "V E L V E T", width / 2, height * .48);
        ctx.shadowBlur = 0;
        ctx.font = "700 27px system-ui, sans-serif";
        ctx.fillStyle = "#ebc989";
        ctx.fillText(jackpot ? "✦    7   7   7    ✦" : "✦     C L U B     ✦", width / 2, height * .80);
    });
}

function glowTexture() {
    return paintTexture(128, 128, (ctx) => {
        const wash = ctx.createRadialGradient(64, 64, 2, 64, 64, 63);
        wash.addColorStop(0, "#fff4cdb0");
        wash.addColorStop(.24, "#ffc34254");
        wash.addColorStop(1, "#ffaa0000");
        ctx.fillStyle = wash;
        ctx.fillRect(0, 0, 128, 128);
        ctx.strokeStyle = "#fff4bf54";
        ctx.lineWidth = 2;
        for (const [x, y] of [[15, 64], [64, 15]]) {
            ctx.beginPath();
            ctx.moveTo(x, y);
            ctx.lineTo(128 - x, 128 - y);
            ctx.stroke();
        }
    });
}

export function build(initial) {
    const { scene, camera, aim } = makeStudio({
        position: [2.12, 3.65, 9.15], target: [.17, 1.95, .18], fov: 34,
        background: "#091711", sideLights: [["#75ffc0", 53, -4, 3, 0], ["#ffa740", 46, 4, 3, 3]],
    });
    const brass = standard("#d4a264", .84, .25);
    const gold = standard("#f2c276", .83, .20);
    const darkBrass = standard("#665235", .73, .37);
    const cabinet = new THREE.MeshPhysicalMaterial({
        color: "#12382a", roughness: .34, metalness: .36, clearcoat: .87, clearcoatRoughness: .26,
    });
    const enamel = new THREE.MeshPhysicalMaterial({
        color: "#14221b", roughness: .28, metalness: .22, clearcoat: .7, clearcoatRoughness: .28,
    });
    const matte = standard("#161713", .16, .64, { map: grainTexture("#96815d", 551) });
    const felt = standard("#f1f3eb", .0, .91, { map: grainTexture("#12372b", 29) });
    scene.fog = new THREE.Fog("#132920", 9.8, 24);
    const stage = mesh(scene, plate(20, 19, .16, 1), felt, [0, -.18, -2.6]);
    stage.rotation.x = -Math.PI / 2;
    const floorShadow = paintTexture(256, 256, (ctx) => {
        const fade = ctx.createRadialGradient(128, 128, 0, 128, 128, 127);
        fade.addColorStop(0, "#020805dd");
        fade.addColorStop(.52, "#020805aa");
        fade.addColorStop(1, "#02080500");
        ctx.fillStyle = fade;
        ctx.fillRect(0, 0, 256, 256);
    });
    const shadow = mesh(scene, new THREE.PlaneGeometry(8, 4.8), new THREE.MeshBasicMaterial({
        map: floorShadow, transparent: true, depthWrite: false,
    }), [0, -.074, 0]);
    shadow.rotation.x = -Math.PI / 2;

    const machine = new THREE.Group();
    scene.add(machine);
    const base = mesh(machine, plate(5.36, 2.47, .21, .29), enamel, [0, .15, .16]);
    base.rotation.x = -Math.PI / 2;
    const baseTrim = mesh(machine, plate(5.17, 2.28, .065, .27), brass, [0, .30, .16]);
    baseTrim.rotation.x = -Math.PI / 2;
    const baseTop = mesh(machine, plate(5.02, 2.12, .17, .28), cabinet, [0, .40, .15]);
    baseTop.rotation.x = -Math.PI / 2;
    mesh(machine, plate(4.44, 2.96, 1.35, .39), cabinet, [0, 1.99, -.31]);
    mesh(machine, plate(4.45, 2.87, .27, .33), darkBrass, [0, 2.05, .50]);
    mesh(machine, plate(4.25, 2.70, .29, .29), enamel, [0, 2.05, .65]);

    const holes = STREET.map((x) => [1.18, 1.06, .16, x, 0]);
    mesh(machine, plate(4.53, 1.43, .23, .23, holes), brass, [0, 2.22, 1.0]);
    mesh(machine, plate(4.34, 1.29, .105, .21, holes), enamel, [0, 2.22, 1.143]);
    const innerHoles = STREET.map((x) => [1.09, .96, .14, x, 0]);
    mesh(machine, plate(4.30, 1.25, .075, .19, innerHoles), gold, [0, 2.22, 1.209]);

    const drum = new THREE.CylinderGeometry(.655, .655, 1.096, 64, 1, true);
    drum.rotateZ(Math.PI / 2);
    const drumMaterial = standard("#ffffff", .02, .51, { map: reelTexture() });
    const reels = STREET.map((x) => mesh(machine, drum, drumMaterial, [x, 2.22, .58]));
    const railGeometry = new THREE.BoxGeometry(1.02, .015, .02);
    const railMaterial = new THREE.MeshBasicMaterial({ color: "#ffd488", transparent: true, opacity: .31 });
    for (const x of STREET) {
        mesh(machine, railGeometry, railMaterial, [x, 2.22, 1.252]);
    }

    mesh(machine, plate(4.20, .74, .41, .24), gold, [0, 3.40, .68]);
    mesh(machine, plate(3.96, .61, .15, .17), matte, [0, 3.40, .93]);
    const marqueePlane = new THREE.PlaneGeometry(3.76, .52);
    const normalSign = mesh(machine, marqueePlane, new THREE.MeshBasicMaterial({ map: marqueeTexture(false) }), [0, 3.40, 1.062]);
    const prizeSign = mesh(machine, marqueePlane, new THREE.MeshBasicMaterial({ map: marqueeTexture(true) }), [0, 3.40, 1.064]);

    mesh(machine, plate(3.70, .47, .27, .18), brass, [0, 1.20, .81]);
    mesh(machine, plate(3.44, .33, .10, .12), matte, [0, 1.20, .995]);
    mesh(machine, plate(.98, .19, .085, .095), gold, [0, 1.20, 1.054]);
    for (const x of [-1.38, 1.38]) {
        const badge = mesh(machine, new THREE.CylinderGeometry(.10, .10, .038, 8), gold, [x, 1.2, 1.057]);
        badge.rotation.x = Math.PI / 2;
    }

    const lever = new THREE.Group();
    lever.position.set(2.49, 1.25, .36);
    machine.add(lever);
    const leverHub = mesh(machine, new THREE.CylinderGeometry(.225, .225, .35, 28), darkBrass, [2.36, 1.25, .36]);
    leverHub.rotation.z = Math.PI / 2;
    mesh(lever, new THREE.CylinderGeometry(.051, .067, 1.36, 16), gold, [.08, .68, 0]);
    mesh(lever, new THREE.SphereGeometry(.214, 24, 18), new THREE.MeshPhysicalMaterial({
        color: "#c62d39", roughness: .22, metalness: .19, clearcoat: 1, clearcoatRoughness: .18,
    }), [.08, 1.44, 0]);
    mesh(lever, new THREE.CylinderGeometry(.12, .12, .08, 24), brass, [.08, 1.23, 0]);

    const lampGeometry = new THREE.SphereGeometry(.043, 10, 8);
    const lamps = [];
    function lamp(x, y) {
        const material = standard("#f4bc67", .15, .35, { emissive: "#ef942b", emissiveIntensity: .45 });
        lamps.push(mesh(machine, lampGeometry, material, [x, y, 1.219]));
    }
    for (let i = 0; i < 13; i += 1) {
        lamp(2.185, 1.07 + i * .166);
        lamp(-2.185, 1.07 + i * .166);
    }
    for (let i = 0; i < 13; i += 1) lamp(-1.85 + i * .308, 3.81);

    const glare = new THREE.Sprite(new THREE.SpriteMaterial({
        map: glowTexture(), transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, opacity: 0,
    }));
    glare.position.set(0, 3.43, 1.35);
    glare.scale.set(4.0, 3.1, 1);
    scene.add(glare);
    const burst = makeBurst(scene, { seed: 777, count: 126, coins: 54, spread: 1.12, size: .22 });
    const prizeOrigin = new THREE.Vector3(0, 2.8, 1.7);
    let state = initial;
    let animation;

    function update(next) {
        if (!next.motion || next.round < state.round) animation = null;
        state = next;
        if (state.motion && state.spin && animation?.started !== state.spin.started) {
            const from = state.visible.map(symbolAngle);
            const to = state.spin.target.map((symbol, index) => {
                return from[index] + TAU * (5 + index) + wrap(symbolAngle(symbol) - from[index]);
            });
            animation = { ...state.spin, from, to };
        }
    }

    function lightCabinet(time, pulse) {
        for (let i = 0; i < lamps.length; i += 1) {
            const chase = Math.max(0, Math.sin(time * 10 - i * .49));
            lamps[i].material.emissiveIntensity = .48 + pulse * (chase * 2.9 + .55);
        }
    }

    function frame(now) {
        if (animation) {
            const elapsed = now - animation.started;
            const progress = clamp(elapsed / animation.duration);
            for (let index = 0; index < reels.length; index += 1) {
                const delay = .035 + index * .051;
                const end = .72 + index * .118;
                const t = clamp((progress - delay) / (end - delay));
                const rebound = Math.sin(clamp((t - .91) / .09) * Math.PI) * .10;
                reels[index].rotation.x = mix(animation.from[index], animation.to[index], smooth(t)) + rebound;
            }
            lever.rotation.x = .99 * Math.sin(smooth(progress / .32) * Math.PI);
            const settled = elapsed >= animation.duration && !state.spin;
            if (settled) animation.settledAt ??= now;
            const after = settled ? (now - animation.settledAt) / 1000 : -1;
            const jackpot = animation.target.every((symbol) => symbol === 0);
            const win = animation.target.every((symbol) => symbol === animation.target[0]);
            const celebrate = settled && win && after < 2.45;
            prizeSign.visible = celebrate && jackpot;
            normalSign.visible = !prizeSign.visible;
            lightCabinet(elapsed / 1000, progress < 1 ? .81 : celebrate ? 1.8 * (1 - smooth(after / 2)) : 0);
            glare.material.opacity = celebrate ? (.64 - .43 * smooth(after / 2)) : .06 * smooth(progress / .5);
            aim(.19 * smooth(progress / .7), .16 * smooth(progress), .07 * smooth(progress));
            burst(celebrate && jackpot ? after : -1, prizeOrigin);
            if (after > (win ? 2.45 : .08)) {
                animation = null;
            } else {
                return { active: true, phase: after < 0 ? "spinning" : celebrate && jackpot ? "jackpot" : null };
            }
        }

        for (let index = 0; index < reels.length; index += 1) {
            reels[index].rotation.x = symbolAngle(state.visible[index]);
        }
        lever.rotation.x = 0;
        normalSign.visible = true;
        prizeSign.visible = false;
        glare.material.opacity = 0;
        aim();
        lightCabinet(0, 0);
        burst(-1, prizeOrigin);
        return { active: false, phase: null };
    }

    return { scene, camera, update, frame };
}
