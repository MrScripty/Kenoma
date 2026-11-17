// Browser viewer for Kenoma laboratories.
//
// Every lab is defined in Rust (crates/biomech_labs) and reached through
// WebAssembly. This file only draws what a lab describes: its controls,
// readouts, 3D scene and plots. It contains no physics.

import * as THREE from './vendor/three.module.js';
// Credit lines that sources ask to be shown with their material, by source id, generated from
// the registry's credit fields by tools/book/sources.py render.
import CREDITS from './credits.js';

const here = new URL('.', import.meta.url);
const siteRoot = new URL('..', here);

let wasmModule;
function loadWasm() {
  wasmModule ??= import(new URL('pkg/biomech_wasm.js', here).href).then(async (module) => {
    await module.default({ module_or_path: new URL('pkg/biomech_wasm_bg.wasm', here) });
    return module;
  });
  return wasmModule;
}

// Colours by role, for light and dark page themes. A reference surface is
// see-through and takes `referenceSurface`, as pale in both themes so that
// it stands out as much from either background; reference lines keep
// `reference` (the desktop viewer's `Palette`).
const PALETTE = {
  light: {
    bone: 0xd9d2c0, muscle: 0xb5483c, tendon: 0xe3c58a, ligament: 0x7fa65a, cartilage: 0x8fc7d6,
    load: 0x3b6ea8, force: 0xc2410c, velocity: 0x0f766e, reference: 0xb9bec7, guide: 0x8a8f98,
    accent: 0x7c3aed, text: '#1f2933', grid: '#d5d9df', axis: '#52606d', referenceSurface: 0xb9bec7,
  },
  dark: {
    bone: 0xcfc8b4, muscle: 0xd4685c, tendon: 0xe8cf9a, ligament: 0x9cc276, cartilage: 0x9fd6e4,
    load: 0x6ea3dc, force: 0xfb923c, velocity: 0x2dd4bf, reference: 0x6b7280, guide: 0x9aa1ab,
    accent: 0xa78bfa, text: '#e5e7eb', grid: '#374151', axis: '#9aa1ab', referenceSurface: 0xb4bac4,
  },
};

function pageIsDark() {
  const bg = getComputedStyle(document.documentElement).getPropertyValue('--bg').trim()
    || getComputedStyle(document.body).backgroundColor;
  const probe = document.createElement('span');
  probe.style.color = bg;
  document.body.append(probe);
  const [r, g, b] = getComputedStyle(probe).color.match(/[\d.]+/g).map(Number);
  probe.remove();
  return 0.2126 * r + 0.7152 * g + 0.0722 * b < 128;
}

const el = (tag, props = {}, ...children) => {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key === 'class') node.className = value;
    else if (key === 'text') node.textContent = value;
    else node.setAttribute(key, value);
  }
  node.append(...children);
  return node;
};

function formatNumber(value) {
  if (!Number.isFinite(value)) return '—';
  const magnitude = Math.abs(value);
  if (magnitude !== 0 && (magnitude < 1e-3 || magnitude >= 1e5)) return value.toExponential(2);
  return value.toFixed(magnitude >= 100 ? 1 : magnitude >= 10 ? 2 : 3);
}

// ---------------------------------------------------------------- 3D view

const UNIT_SPHERE = new THREE.SphereGeometry(1, 28, 18);
// The ball at each end of a round bar: a bar is a few millimetres thick and
// its ends mostly meet another bar's, so a coarse ball looks the same. A limb
// draws hundreds of them, and the fine ball would be most of every frame's
// triangles.
const BAR_END = new THREE.SphereGeometry(1, 12, 8);
const UNIT_CYLINDER = new THREE.CylinderGeometry(1, 1, 1, 20, 1, false);
const UNIT_CONE = new THREE.ConeGeometry(1, 1, 20);
const UNIT_BOX = new THREE.BoxGeometry(2, 2, 2);
const UP = new THREE.Vector3(0, 1, 0);
const IDENTITY = new THREE.Quaternion();

// The horizontal direction in which a camera at `azimuth` degrees looks.
function lineOfSight(azimuth) {
  const angle = THREE.MathUtils.degToRad(azimuth);
  return new THREE.Vector3(-Math.sin(angle), 0, -Math.cos(angle));
}

// The unit direction in which a ruler along `along` draws its ticks, by the
// rule of `Item::Ruler` in crates/biomech_labs/src/view.rs (and `ruler_across`
// in the desktop viewer): square to the ruler and to `sight`, the horizontal
// direction in which the lab's own camera looks, pointing up, or for an
// upright ruler to the right as that camera sees it. A ruler along the line
// of sight has no such direction and takes world up.
function rulerAcross(along, sight) {
  const across = along.clone().cross(sight);
  if (across.length() <= 1e-6 * along.length() * sight.length()) return UP.clone();
  across.normalize();
  if (Math.abs(across.y) > 1e-6) return across.multiplyScalar(Math.sign(across.y));
  return across.dot(sight.clone().cross(UP)) < 0 ? across.negate() : across;
}

// Pixels kept between a callout and the view's edge, between two callouts of
// one column, and between the column and the drawing's box: CALLOUT_MARGIN,
// CALLOUT_GAP and CALLOUT_CLEARANCE of crates/biomech_labs/src/view.rs.
const CALLOUT_MARGIN = 4, CALLOUT_GAP = 3, CALLOUT_CLEARANCE = 8;

// Lays out the labels of an `Item::Callouts` in a view `width` by `height`
// pixels, beside the box round `drawing` (the points of its `clear_of` as
// they appear, [x, y] with y down), by the rule stated on that item and
// written in Rust as `lay_out_callouts` in crates/biomech_labs/src/view.rs,
// which the desktop viewer uses. Each label is { anchor: [x, y], size:
// [width, height] }; returns, in the same order, { centre: [x, y], leader:
// [[x, y], [x, y]] }.
function layOutCallouts(width, height, drawing, labels) {
  const marked = drawing.length ? drawing : labels.map((label) => label.anchor);
  let left = Infinity, right = -Infinity;
  for (const [x] of marked) { left = Math.min(left, x); right = Math.max(right, x); }
  if (left > right) return [];
  left = Math.min(Math.max(left, 0), width);
  right = Math.min(Math.max(right, 0), width);
  const onLeft = left >= width - right;
  const across = ([w]) => (onLeft
    ? Math.max(left - CALLOUT_CLEARANCE - w / 2, CALLOUT_MARGIN + w / 2)
    : Math.min(right + CALLOUT_CLEARANCE + w / 2, width - CALLOUT_MARGIN - w / 2));
  // Top to bottom by the height of each label's point; Array.sort is
  // stable, so level points keep the order given.
  const order = labels.map((_, index) => index).sort((a, b) => labels[a].anchor[1] - labels[b].anchor[1]);
  const half = (index) => labels[index].size[1] / 2;
  const heights = order.map((index) => labels[index].anchor[1]);
  for (let i = 1; i < order.length; i++) {
    heights[i] = Math.max(heights[i], heights[i - 1] + half(order[i - 1]) + CALLOUT_GAP + half(order[i]));
  }
  for (let i = order.length - 1; i >= 0; i--) {
    const lowest = i === order.length - 1
      ? height - CALLOUT_MARGIN - half(order[i])
      : heights[i + 1] - half(order[i + 1]) - CALLOUT_GAP - half(order[i]);
    heights[i] = Math.min(heights[i], lowest);
  }
  for (let i = 0; i < order.length; i++) {
    const highest = i === 0
      ? CALLOUT_MARGIN + half(order[i])
      : heights[i - 1] + half(order[i - 1]) + CALLOUT_GAP + half(order[i]);
    heights[i] = Math.max(heights[i], highest);
  }
  const placed = new Array(labels.length);
  order.forEach((index, i) => {
    const label = labels[index], y = heights[i], x = across(label.size);
    const edge = onLeft ? x + label.size[0] / 2 : x - label.size[0] / 2;
    placed[index] = { centre: [x, y], leader: [[edge, y], label.anchor] };
  });
  return placed;
}

const SVG = 'http://www.w3.org/2000/svg';

// One sRGB channel (0 to 1) in linear light: vertex colours are given to
// three.js in linear light, as the desktop viewer gives them to the GPU.
const linearFromSrgb = (c) => (c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4));

// A legend's number: about four significant figures, as the desktop viewer writes it.
function legendNumber(value) {
  const magnitude = Math.abs(value);
  const decimals = magnitude >= 100 || magnitude === 0 ? 0 : magnitude >= 10 ? 1 : magnitude >= 1 ? 2 : 3;
  return value.toFixed(decimals);
}

class SceneView {
  constructor(host, camera) {
    this.host = host;
    // The view the lab asks for: where "Reset view" returns to.
    this.home = { ...camera, target: [...camera.target], extent: [...camera.extent] };
    // A view the lab asks for as its scene moves, which `home` glides towards.
    this.wanted = null;
    this.glidedAt = 0;
    this.canvas = el('canvas');
    this.labels = el('div', { class: 'klab-labels', 'aria-hidden': 'true' });
    // The leaders of callouts, drawn over the scene and under the labels.
    this.leaders = document.createElementNS(SVG, 'svg');
    this.leaders.setAttribute('class', 'klab-leaders');
    this.leaders.setAttribute('aria-hidden', 'true');
    // Keys to the colours of fields drawn on surfaces (`Item::Legend`).
    this.legends = el('div', { class: 'klab-legends' });
    host.append(this.canvas, this.leaders, this.labels, this.legends);
    this.renderer = new THREE.WebGLRenderer({ canvas: this.canvas, antialias: true, alpha: true });
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.scene = new THREE.Scene();
    this.scene.add(new THREE.HemisphereLight(0xffffff, 0x8892a0, 1.6));
    const sun = new THREE.DirectionalLight(0xffffff, 1.4);
    sun.position.set(0.4, 1, 0.8);
    this.scene.add(sun);
    this.items = new THREE.Group();
    this.scene.add(this.items);
    // The lab's named surfaces: one geometry each, built once, and one mesh
    // per placement, kept between frames and only moved.
    this.assetGeometry = new Map();
    this.placed = new THREE.Group();
    this.scene.add(this.placed);
    // Round bars: every bar and every ball at a bar's end of one material
    // drawn as one instanced mesh, kept between frames. A limb with dozens
    // of muscle paths has hundreds of bars, and one draw call each would
    // cost more than everything else in a frame.
    this.instanced = new THREE.Group();
    this.scene.add(this.instanced);
    this.instancePool = new Map();
    // The vertical field of view is FIELD_OF_VIEW_DEGREES of
    // crates/biomech_labs/src/view.rs, which labs fit their views for.
    this.camera = new THREE.PerspectiveCamera(32, 1, 0.01, 200);
    this.materials = new Map();
    this.distance = NaN;
    this.resize();
    this.resetView();
    this.installControls();
    new ResizeObserver(() => this.resize()).observe(host);
  }

  // Builds the geometry of every surface the lab will place by name.
  setAssets(assets) {
    for (const geometry of this.assetGeometry.values()) geometry.dispose();
    this.assetGeometry.clear();
    this.placed.clear();
    for (const asset of assets) {
      const geometry = new THREE.BufferGeometry();
      geometry.setAttribute('position', new THREE.Float32BufferAttribute(asset.vertices.flat(), 3));
      geometry.setIndex(asset.triangles.flat());
      geometry.computeVertexNormals();
      this.assetGeometry.set(asset.name, geometry);
    }
  }

  // A lab whose scene moves about asks to be kept in view. The view glides
  // to what it asks for, or goes there at once when `snap` is set; whatever
  // the reader has turned or zoomed is kept.
  follow(camera, snap = false) {
    this.wanted = camera;
    this.home.azimuth = camera.azimuth;
    this.home.elevation = camera.elevation;
    if (snap) this.arrive(1);
  }

  // Moves the requested view the fraction `blend` of the way to the one the
  // lab wants now. Returns whether it has not yet arrived.
  arrive(blend) {
    const wanted = this.wanted;
    if (!wanted) return false;
    const zoomed = this.distance / this.fitDistance();
    let apart = 0;
    const towards = (from, to) => from.map((value, index) => {
      apart = Math.max(apart, Math.abs(to[index] - value) * (1 - blend));
      return value + (to[index] - value) * blend;
    });
    this.home.target = towards(this.home.target, wanted.target);
    this.home.extent = towards(this.home.extent, wanted.extent);
    const settled = apart <= 1e-4;
    if (settled) {
      this.home.target = [...wanted.target];
      this.home.extent = [...wanted.extent];
    }
    this.target = new THREE.Vector3(...this.home.target);
    this.distance = this.fitDistance() * (Number.isFinite(zoomed) ? zoomed : 1);
    this.placeCamera();
    return !settled;
  }

  // One frame of the glide: closes on the wanted view with a time constant
  // of 0.15 s, whatever the frame rate. A slow frame counts for up to half a
  // second, so that where drawing is slow the view still settles in a few
  // frames; a longer gap, as after the page was hidden, counts as no more.
  glide(now) {
    if (!this.wanted || !this.gliding) { this.glidedAt = now; return; }
    const elapsed = Math.min(Math.max((now - this.glidedAt) / 1000, 0), 0.5);
    this.glidedAt = now;
    this.gliding = this.arrive(1 - Math.exp(-elapsed / 0.15));
  }

  resetView() {
    if (this.wanted) {
      this.home.target = [...this.wanted.target];
      this.home.extent = [...this.wanted.extent];
      this.gliding = false;
    }
    this.azimuth = THREE.MathUtils.degToRad(this.home.azimuth);
    this.elevation = THREE.MathUtils.degToRad(this.home.elevation);
    this.distance = this.fitDistance();
    this.target = new THREE.Vector3(...this.home.target);
    this.placeCamera();
  }

  // Distance at which the lab's requested width and height both fit the view.
  fitDistance() {
    const half = Math.tan(THREE.MathUtils.degToRad(this.camera.fov / 2));
    const [width, height] = this.home.extent;
    return Math.max(height / (2 * half), width / (2 * half * this.camera.aspect));
  }

  placeCamera() {
    const c = Math.cos(this.elevation);
    this.camera.position.set(
      this.target.x + this.distance * c * Math.sin(this.azimuth),
      this.target.y + this.distance * Math.sin(this.elevation),
      this.target.z + this.distance * c * Math.cos(this.azimuth),
    );
    this.camera.lookAt(this.target);
    this.dirty = true;
  }

  orbit(dAzimuth, dElevation) {
    this.azimuth += dAzimuth;
    this.elevation = THREE.MathUtils.clamp(this.elevation + dElevation, -1.45, 1.45);
    this.placeCamera();
  }

  zoom(factor) {
    const fit = this.fitDistance();
    this.distance = THREE.MathUtils.clamp(this.distance * factor, fit * 0.15, fit * 6);
    this.placeCamera();
  }

  installControls() {
    const host = this.host;
    const pointers = new Map();
    let pinch = 0;
    host.addEventListener('pointerdown', (event) => {
      host.setPointerCapture(event.pointerId);
      pointers.set(event.pointerId, [event.clientX, event.clientY]);
    });
    host.addEventListener('pointermove', (event) => {
      const last = pointers.get(event.pointerId);
      if (!last) return;
      pointers.set(event.pointerId, [event.clientX, event.clientY]);
      if (pointers.size === 1) {
        this.orbit(-(event.clientX - last[0]) * 0.008, (event.clientY - last[1]) * 0.008);
      } else if (pointers.size === 2) {
        const [a, b] = [...pointers.values()];
        const spread = Math.hypot(a[0] - b[0], a[1] - b[1]);
        if (pinch) this.zoom(pinch / spread);
        pinch = spread;
      }
    });
    const release = (event) => { pointers.delete(event.pointerId); pinch = 0; };
    host.addEventListener('pointerup', release);
    host.addEventListener('pointercancel', release);
    // Wheel zooms only while the view has focus, so reading the page is never hijacked.
    host.addEventListener('wheel', (event) => {
      if (document.activeElement !== host) return;
      event.preventDefault();
      this.zoom(Math.exp(event.deltaY * 0.001));
    }, { passive: false });
    host.addEventListener('keydown', (event) => {
      const step = 0.1;
      const actions = {
        ArrowLeft: () => this.orbit(-step, 0), ArrowRight: () => this.orbit(step, 0),
        ArrowUp: () => this.orbit(0, step), ArrowDown: () => this.orbit(0, -step),
        '+': () => this.zoom(0.85), '=': () => this.zoom(0.85), '-': () => this.zoom(1.18),
        Home: () => this.resetView(),
      };
      if (actions[event.key]) { event.preventDefault(); actions[event.key](); }
    });
  }

  resize() {
    const { clientWidth: width, clientHeight: height } = this.host;
    if (!width || !height) return;
    this.renderer.setSize(width, height, false);
    const zoomed = this.distance / this.fitDistance();
    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();
    this.distance = this.fitDistance() * (Number.isFinite(zoomed) ? zoomed : 1);
    this.placeCamera();
  }

  material(role, palette) {
    const faded = role === 'reference';
    const color = faded ? palette.referenceSurface : palette[role] ?? palette.guide;
    const key = `${role}:${color}`;
    if (!this.materials.has(key)) {
      this.materials.set(key, new THREE.MeshStandardMaterial({
        color, roughness: 0.65, metalness: 0.05, side: THREE.DoubleSide,
        transparent: faded, opacity: faded ? 0.55 : 1,
      }));
    }
    return this.materials.get(key);
  }

  bar(from, to, radius, material) {
    const a = new THREE.Vector3(...from), b = new THREE.Vector3(...to);
    const axis = b.clone().sub(a), length = axis.length();
    const mesh = new THREE.Mesh(UNIT_CYLINDER, material);
    mesh.position.copy(a).addScaledVector(axis, 0.5);
    mesh.scale.set(radius, Math.max(length, 1e-9), radius);
    if (length > 1e-12) mesh.quaternion.setFromUnitVectors(UP, axis.normalize());
    return mesh;
  }

  // Adds one instance of `geometry` in `material` with the transform `matrix`.
  instance(geometry, material, matrix) {
    const key = `${geometry.uuid}:${material.uuid}`;
    let entry = this.instancePool.get(key);
    if (!entry) {
      entry = { geometry, material, matrices: [], mesh: null };
      this.instancePool.set(key, entry);
    }
    entry.matrices.push(matrix);
  }

  // A round bar between two points with a ball at each end, as instances.
  instancedBar(from, to, radius, material) {
    const a = new THREE.Vector3(...from), b = new THREE.Vector3(...to);
    const axis = b.clone().sub(a), length = axis.length();
    const turn = new THREE.Quaternion();
    if (length > 1e-12) turn.setFromUnitVectors(UP, axis.clone().normalize());
    const middle = a.clone().addScaledVector(axis, 0.5);
    this.instance(UNIT_CYLINDER, material,
      new THREE.Matrix4().compose(middle, turn, new THREE.Vector3(radius, Math.max(length, 1e-9), radius)));
    const ball = new THREE.Vector3(radius, radius, radius);
    for (const end of [a, b]) this.instance(BAR_END, material, new THREE.Matrix4().compose(end, IDENTITY, ball));
  }

  // Makes the instanced meshes match the instances added since the last call.
  flushInstances() {
    for (const [key, entry] of this.instancePool) {
      const count = entry.matrices.length;
      if (!count) {
        if (entry.mesh) { this.instanced.remove(entry.mesh); entry.mesh.dispose(); }
        this.instancePool.delete(key);
        continue;
      }
      if (!entry.mesh || entry.mesh.instanceMatrix.count < count) {
        if (entry.mesh) { this.instanced.remove(entry.mesh); entry.mesh.dispose(); }
        entry.mesh = new THREE.InstancedMesh(entry.geometry, entry.material, Math.max(count, 16));
        entry.mesh.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
        // Instances lie anywhere in the scene; the mesh's own bounds would be its first ones.
        entry.mesh.frustumCulled = false;
        this.instanced.add(entry.mesh);
      }
      entry.matrices.forEach((matrix, index) => entry.mesh.setMatrixAt(index, matrix));
      entry.mesh.count = count;
      entry.mesh.instanceMatrix.needsUpdate = true;
      entry.matrices = [];
    }
  }

  ball(center, radius, material) {
    const mesh = new THREE.Mesh(UNIT_SPHERE, material);
    mesh.position.set(...center);
    mesh.scale.setScalar(radius);
    return mesh;
  }

  polyline(points, color, segments = false) {
    const geometry = new THREE.BufferGeometry().setFromPoints(points.map((p) => new THREE.Vector3(...p)));
    const material = new THREE.LineBasicMaterial({ color });
    return segments ? new THREE.LineSegments(geometry, material) : new THREE.Line(geometry, material);
  }

  draw(items, palette) {
    for (const child of [...this.items.children]) {
      if (child.isLine) { child.geometry.dispose(); child.material.dispose(); }
      if (child.userData.ownsGeometry) child.geometry.dispose();
      this.items.remove(child);
    }
    const labels = [];
    const legends = [];
    const thin = this.distance * 0.004;
    let placed = 0;
    for (const item of items) {
      const material = item.role ? this.material(item.role, palette) : null;
      switch (item.type) {
        case 'sphere':
          this.items.add(this.ball(item.center, item.radius, material));
          break;
        case 'capsule':
          this.instancedBar(item.from, item.to, item.radius, material);
          break;
        case 'line':
          this.items.add(this.polyline(item.points, palette[item.role] ?? palette.guide));
          break;
        case 'arrow': {
          const a = new THREE.Vector3(...item.from), b = new THREE.Vector3(...item.to);
          const direction = b.clone().sub(a), length = direction.length();
          if (length < 1e-9) break;
          direction.normalize();
          const head = Math.min(length * 0.35, thin * 9);
          const neck = b.clone().addScaledVector(direction, -head);
          this.items.add(this.bar(item.from, neck.toArray(), thin * 1.3, material));
          const cone = new THREE.Mesh(UNIT_CONE, material);
          cone.position.copy(neck).addScaledVector(direction, head / 2);
          cone.scale.set(thin * 3.2, head, thin * 3.2);
          cone.quaternion.setFromUnitVectors(UP, direction);
          this.items.add(cone);
          if (item.label) labels.push({ at: b.toArray(), text: item.label, role: item.role, lift: 14 });
          break;
        }
        case 'box': {
          const mesh = new THREE.Mesh(UNIT_BOX, material);
          const [x, y, z] = item.axes.map((axis) => new THREE.Vector3(...axis));
          mesh.quaternion.setFromRotationMatrix(new THREE.Matrix4().makeBasis(x, y, z));
          mesh.position.set(...item.center);
          mesh.scale.set(...item.half_extents);
          this.items.add(mesh);
          break;
        }
        case 'mesh': {
          const geometry = new THREE.BufferGeometry();
          geometry.setAttribute('position', new THREE.Float32BufferAttribute(item.vertices.flat(), 3));
          geometry.setIndex(item.triangles.flat());
          geometry.computeVertexNormals();
          const mesh = new THREE.Mesh(geometry, material);
          mesh.userData.ownsGeometry = true;
          this.items.add(mesh);
          break;
        }
        case 'field': {
          const geometry = new THREE.BufferGeometry();
          geometry.setAttribute('position', new THREE.Float32BufferAttribute(item.vertices.flat(), 3));
          geometry.setAttribute('color', new THREE.Float32BufferAttribute(item.colours.flat().map(linearFromSrgb), 3));
          geometry.setIndex(item.triangles.flat());
          geometry.computeVertexNormals();
          if (!this.fieldMaterial) {
            this.fieldMaterial = new THREE.MeshStandardMaterial({
              color: 0xffffff, vertexColors: true, roughness: 0.65, metalness: 0.05, side: THREE.DoubleSide,
            });
          }
          const mesh = new THREE.Mesh(geometry, this.fieldMaterial);
          mesh.userData.ownsGeometry = true;
          this.items.add(mesh);
          break;
        }
        case 'legend':
          legends.push(item);
          break;
        case 'asset': {
          const geometry = this.assetGeometry.get(item.name);
          if (!geometry) break;
          let mesh = this.placed.children[placed];
          if (!mesh) {
            mesh = new THREE.Mesh(geometry, material);
            mesh.matrixAutoUpdate = false;
            this.placed.add(mesh);
          }
          mesh.geometry = geometry;
          mesh.material = material;
          const [x, y, z] = item.axes.map((axis) => new THREE.Vector3(...axis).multiplyScalar(item.scale));
          mesh.matrix.makeBasis(x, y, z).setPosition(...item.origin);
          mesh.matrixWorldNeedsUpdate = true;
          placed += 1;
          break;
        }
        case 'label':
          labels.push({ at: item.at, text: item.text });
          break;
        case 'callouts': {
          // Laid out on screen in `render`, beside what `clear_of` marks out.
          const group = { clear: item.clear_of };
          for (const callout of item.labels) labels.push({ at: callout.at, text: callout.text, group });
          break;
        }
        case 'ruler': {
          const a = new THREE.Vector3(...item.from), b = new THREE.Vector3(...item.to);
          const length = a.distanceTo(b);
          const across = rulerAcross(b.clone().sub(a), lineOfSight(this.home.azimuth));
          // The horizontal part of the tick direction: none for a level ruler.
          const share = Math.sqrt(Math.max(1 - across.y * across.y, 0));
          const ticks = [];
          for (let i = 0; i <= item.ticks; i++) {
            const p = a.clone().lerp(b, i / item.ticks);
            const major = item.major > 0 && i % item.major === 0;
            const half = length * (major ? 0.022 : 0.011);
            ticks.push(p.clone().addScaledVector(across, -half).toArray(), p.clone().addScaledVector(across, half).toArray());
            if (major) {
              const value = item.value_from + ((item.value_to - item.value_from) * i) / item.ticks;
              const at = p.clone().addScaledVector(across, -length * 0.05).toArray();
              const label = { at, text: `${+value.toFixed(3)} ${item.unit}`.trim() };
              if (share > 0) Object.assign(label, { ruler: p.toArray(), share });
              labels.push(label);
            }
          }
          this.items.add(this.polyline([item.from, item.to], palette.guide));
          this.items.add(this.polyline(ticks, palette.guide, true));
          break;
        }
        case 'arc': {
          const axis = new THREE.Vector3(...item.axis).normalize();
          const start = new THREE.Vector3(...item.start).normalize().multiplyScalar(item.radius);
          const centre = new THREE.Vector3(...item.center);
          const points = [];
          const steps = Math.max(2, Math.ceil(Math.abs(item.angle) / 0.08));
          for (let i = 0; i <= steps; i++) {
            points.push(centre.clone().add(start.clone().applyAxisAngle(axis, (item.angle * i) / steps)).toArray());
          }
          this.items.add(this.polyline(points, palette.accent));
          if (item.label) {
            const mid = centre.clone().add(start.clone().applyAxisAngle(axis, item.angle / 2).multiplyScalar(1.45));
            labels.push({ at: mid.toArray(), text: item.label, role: 'accent' });
          }
          break;
        }
        default:
          break;
      }
    }
    while (this.placed.children.length > placed) this.placed.remove(this.placed.children[placed]);
    this.flushInstances();
    this.drawLegends(legends);
    this.pendingLabels = labels;
    this.palette = palette;
    this.dirty = true;
  }

  // Each legend at the right-hand edge of the view: its title, a bar of its
  // colours from `min` at the foot to `max` at the head, and the two ends
  // and the middle numbered in its unit.
  drawLegends(legends) {
    while (this.legends.children.length < legends.length) {
      this.legends.append(el('div', { class: 'klab-legend' }, el('div', { class: 'klab-legend-title' }),
        el('div', { class: 'klab-legend-body' }, el('div', { class: 'klab-legend-bar' }),
          el('div', { class: 'klab-legend-numbers' }, el('span'), el('span'), el('span')))));
    }
    while (this.legends.children.length > legends.length) this.legends.lastChild.remove();
    legends.forEach((legend, index) => {
      const node = this.legends.children[index];
      node.querySelector('.klab-legend-title').textContent = legend.title;
      const stops = legend.colours
        .map((c) => `rgb(${c.map((v) => Math.round(Math.min(Math.max(v, 0), 1) * 255)).join(',')})`)
        .reverse();
      node.querySelector('.klab-legend-bar').style.background = `linear-gradient(to bottom, ${stops.join(', ')})`;
      const values = [legend.max, 0.5 * (legend.min + legend.max), legend.min];
      [...node.querySelectorAll('.klab-legend-numbers span')].forEach((span, i) => {
        span.textContent = `${legendNumber(values[i])} ${legend.unit}`.trim();
      });
    });
  }

  render() {
    this.glide(performance.now());
    if (!this.dirty) return;
    this.dirty = false;
    this.renderer.render(this.scene, this.camera);
    const { clientWidth: width, clientHeight: height } = this.host;
    const labels = this.pendingLabels ?? [];
    while (this.labels.children.length < labels.length) this.labels.append(el('span'));
    while (this.labels.children.length > labels.length) this.labels.lastChild.remove();
    // Texts are written first and sizes read after, so that the page is
    // laid out once for all the labels and not once for each.
    const shown = labels.map((label, index) => {
      const node = this.labels.children[index];
      const p = new THREE.Vector3(...label.at).project(this.camera);
      if (node.textContent !== label.text) node.textContent = label.text;
      node.dataset.role = label.role ?? '';
      node.hidden = p.z > 1 || Math.abs(p.x) > 1.1 || Math.abs(p.y) > 1.1;
      return { node, label, p };
    });
    for (const entry of shown) {
      entry.halfWidth = entry.node.offsetWidth / 2 + 2;
      entry.halfHeight = entry.node.offsetHeight / 2 + 2;
    }
    // Callouts: each group's labels in a column beside its drawing, with leaders.
    const groups = new Map();
    for (const entry of shown) {
      if (!entry.label.group) continue;
      entry.node.hidden = entry.p.z > 1;
      if (entry.node.hidden) continue;
      if (!groups.has(entry.label.group)) groups.set(entry.label.group, []);
      groups.get(entry.label.group).push(entry);
    }
    const pixels = (p) => [((p.x + 1) / 2) * width, ((1 - p.y) / 2) * height];
    const leaders = [];
    for (const [group, entries] of groups) {
      const drawing = [];
      for (const point of group.clear) {
        const p = new THREE.Vector3(...point).project(this.camera);
        if (p.z <= 1) drawing.push(pixels(p));
      }
      const placed = layOutCallouts(width, height, drawing, entries.map((entry) => ({
        anchor: pixels(entry.p), size: [entry.node.offsetWidth, entry.node.offsetHeight],
      })));
      entries.forEach((entry, index) => {
        const { centre: [x, y], leader } = placed[index];
        entry.node.style.transform = `translate(-50%, -50%) translate(${x}px, ${y}px)`;
        leaders.push(leader);
      });
    }
    while (this.leaders.children.length < leaders.length) this.leaders.append(document.createElementNS(SVG, 'line'));
    while (this.leaders.children.length > leaders.length) this.leaders.lastChild.remove();
    leaders.forEach(([[x1, y1], [x2, y2]], index) => {
      const line = this.leaders.children[index];
      line.setAttribute('x1', x1); line.setAttribute('y1', y1);
      line.setAttribute('x2', x2); line.setAttribute('y2', y2);
    });
    if (this.palette) this.leaders.style.stroke = `#${this.palette.guide.toString(16).padStart(6, '0')}`;
    for (const { node, label, p, halfWidth, halfHeight } of shown) {
      if (label.group) continue;
      // A ruler's number moves sideways clear of its ruler: by `share` of
      // half its width, in the sideways part of the on-screen direction from
      // its point on the ruler (see `Beside` in the desktop viewer).
      let aside = 0;
      if (label.share) {
        const q = new THREE.Vector3(...label.ruler).project(this.camera);
        const dx = ((p.x - q.x) / 2) * width, dy = ((p.y - q.y) / 2) * height;
        const distance = Math.hypot(dx, dy);
        if (distance >= 1) aside = (label.share * dx / distance) * (node.offsetWidth / 2);
      }
      // Keep the whole label inside the view, and lift arrow labels clear of their arrow.
      const x = Math.min(Math.max(((p.x + 1) / 2) * width + aside, halfWidth), Math.max(width - halfWidth, halfWidth));
      const y = Math.min(Math.max(((1 - p.y) / 2) * height - (label.lift ?? 0), halfHeight), Math.max(height - halfHeight, halfHeight));
      node.style.transform = `translate(-50%, -50%) translate(${x}px, ${y}px)`;
    }
  }
}

// ------------------------------------------------------------------ plots

function niceTicks(min, max, count = 5) {
  const span = max - min || 1;
  const raw = span / count;
  const power = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 5, 10].map((m) => m * power).find((s) => s >= raw);
  const ticks = [];
  for (let t = Math.ceil(min / step) * step; t <= max + step * 1e-9; t += step) ticks.push(+t.toPrecision(12));
  return ticks;
}

const SERIES_COLOURS = ['load', 'force', 'accent', 'velocity'];

// Colour key for each series: exact solutions share the neutral axis colour,
// and the others take palette colours in order.
function seriesColours(series) {
  let next = 0;
  return series.map((s) => (s.kind === 'exact' ? 'axis' : SERIES_COLOURS[next++ % SERIES_COLOURS.length]));
}

function drawPlot(canvas, spec, data, palette) {
  const ratio = Math.min(devicePixelRatio, 2);
  const width = canvas.clientWidth, height = canvas.clientHeight;
  if (!width || !height) return;
  if (canvas.width !== width * ratio || canvas.height !== height * ratio) {
    canvas.width = width * ratio; canvas.height = height * ratio;
  }
  const g = canvas.getContext('2d');
  g.setTransform(ratio, 0, 0, ratio, 0, 0);
  g.clearRect(0, 0, width, height);
  const pad = { left: 52, right: 12, top: 10, bottom: 34 };
  const all = data.series.flatMap((s) => s.points).concat(data.cursor ? [data.cursor] : []);
  let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity];
  for (const [x, y] of all) {
    if (!Number.isFinite(x) || !Number.isFinite(y)) continue;
    x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y);
  }
  if (!Number.isFinite(x0)) { x0 = 0; x1 = 1; y0 = 0; y1 = 1; }
  if (x1 - x0 < 1e-12) x1 = x0 + 1;
  if (y1 - y0 < 1e-12) { y0 -= 0.5; y1 += 0.5; }
  const margin = (y1 - y0) * 0.08;
  y0 -= margin; y1 += margin;
  const sx = (x) => pad.left + ((x - x0) / (x1 - x0)) * (width - pad.left - pad.right);
  const sy = (y) => height - pad.bottom - ((y - y0) / (y1 - y0)) * (height - pad.top - pad.bottom);
  const css = (value) => `#${value.toString(16).padStart(6, '0')}`;

  g.font = '11px system-ui, sans-serif';
  g.strokeStyle = palette.grid; g.fillStyle = palette.axis; g.lineWidth = 1;
  g.textAlign = 'center'; g.textBaseline = 'top';
  for (const t of niceTicks(x0, x1)) {
    g.beginPath(); g.moveTo(sx(t), pad.top); g.lineTo(sx(t), height - pad.bottom); g.stroke();
    g.fillText(String(t), sx(t), height - pad.bottom + 4);
  }
  g.textAlign = 'right'; g.textBaseline = 'middle';
  for (const t of niceTicks(y0, y1)) {
    g.beginPath(); g.moveTo(pad.left, sy(t)); g.lineTo(width - pad.right, sy(t)); g.stroke();
    g.fillText(String(t), pad.left - 5, sy(t));
  }
  g.textAlign = 'center'; g.textBaseline = 'bottom';
  g.fillText(spec.x_label, (pad.left + width - pad.right) / 2, height - 2);
  g.save(); g.translate(11, (pad.top + height - pad.bottom) / 2); g.rotate(-Math.PI / 2);
  g.textBaseline = 'top'; g.fillText(spec.y_label, 0, 0); g.restore();

  const keys = seriesColours(data.series);
  data.series.forEach((series, index) => {
    const colour = keys[index] === 'axis' ? palette.axis : css(palette[keys[index]]);
    g.strokeStyle = colour; g.fillStyle = colour; g.lineWidth = 1.8;
    if (series.kind === 'measured') {
      for (const [x, y] of series.points) { g.beginPath(); g.arc(sx(x), sy(y), 3.2, 0, 2 * Math.PI); g.fill(); }
      return;
    }
    g.setLineDash(series.kind === 'exact' ? [5, 4] : []);
    g.beginPath();
    series.points.forEach(([x, y], i) => (i ? g.lineTo(sx(x), sy(y)) : g.moveTo(sx(x), sy(y))));
    g.stroke(); g.setLineDash([]);
  });
  if (data.cursor) {
    g.fillStyle = palette.text;
    g.beginPath(); g.arc(sx(data.cursor[0]), sy(data.cursor[1]), 3.5, 0, 2 * Math.PI); g.fill();
  }
}

// ---------------------------------------------------------------- element

let labCounter = 0;

// A view narrower than this many pixels is a phone's (a lab tells its narrow
// layout by the same width, as `NARROW_VIEW_PIXELS` in the elbow-strength
// lab), and may be taller than it is wide.
const PHONE_VIEW = 400;

// Width over height of the 3D view of a lab asking for `camera`, in a view
// `width` pixels wide: that of the region the camera must show, so that a
// wide, flat scene gets a shorter view and a tall one a taller view, within
// limits. On a page as wide as the book's a view is never taller than it is
// wide; on a phone's it may be twice as tall, since there the scene would
// otherwise be drawn small in a narrow strip.
function viewShape(camera, width) {
  const least = width < PHONE_VIEW ? 0.5 : 1.05;
  return Math.min(Math.max(camera.extent[0] / camera.extent[1], least), 2.4);
}

class KenomaLab extends HTMLElement {
  connectedCallback() {
    if (this.started) return;
    this.started = true;
    this.classList.add('klab');
    this.append(el('p', { class: 'klab-loading', text: 'Interactive laboratory: loading when scrolled into view…' }));
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) { observer.disconnect(); this.start(); }
    }, { rootMargin: '400px' });
    observer.observe(this);
  }

  async start() {
    try {
      const wasm = await loadWasm();
      this.lab = new wasm.LabHandle(this.getAttribute('name'));
      this.description = JSON.parse(this.lab.describe());
      // Surfaces the scene places by name are read once, here.
      this.assets = JSON.parse(this.lab.assets());
      this.build();
      this.refresh();
      this.dataset.ready = 'true';
    } catch (error) {
      this.replaceChildren(el('p', { class: 'klab-error', role: 'alert', text: `This laboratory could not start: ${error.message ?? error}` }));
      this.dataset.ready = 'error';
    }
  }

  build() {
    const d = this.description;
    const uid = `klab-${++labCounter}`;
    this.setAttribute('role', 'region');
    this.setAttribute('aria-label', `Interactive laboratory: ${d.title}`);

    this.view = el('div', {
      class: 'klab-view', tabindex: '0', role: 'img',
      'aria-label': '3D view of the model. Drag or use the arrow keys to rotate, plus and minus to zoom, Home to reset.',
    });
    this.view.style.aspectRatio = String(viewShape(d.camera, Infinity));
    try {
      this.sceneView = new SceneView(this.view, d.camera);
      this.sceneView.setAssets(this.assets);
    } catch {
      this.view.replaceChildren(el('p', { class: 'klab-error', text: '3D drawing is not available in this browser. The controls, numbers and plots below still work.' }));
    }

    this.playButton = el('button', { type: 'button', text: 'Play' });
    const stepButton = el('button', { type: 'button', text: 'Step' });
    const resetButton = el('button', { type: 'button', text: 'Reset' });
    const viewButton = el('button', { type: 'button', text: 'Reset view' });
    this.clock = el('output', { class: 'klab-time' });
    this.playButton.addEventListener('click', () => this.setPlaying(!this.playing));
    stepButton.addEventListener('click', () => { this.setPlaying(false); this.advance(d.frame_seconds * 6); });
    resetButton.addEventListener('click', () => { this.setPlaying(false); this.lab.reset(); this.refresh(); });
    viewButton.addEventListener('click', () => this.sceneView?.resetView());
    const transport = el('div', { class: 'klab-transport' }, this.playButton, stepButton, resetButton, viewButton, this.clock);

    const controls = el('div', { class: 'klab-controls' });
    for (const control of d.controls) {
      const id = `${uid}-${control.name}`;
      const value = el('output', { for: id });
      let input;
      if (control.kind.type === 'range') {
        input = el('input', { id, type: 'range', min: control.kind.min, max: control.kind.max, step: control.kind.step, value: control.default });
        const show = () => { value.textContent = `${Number(input.value)} ${control.unit}`.trim(); };
        input.addEventListener('input', () => { show(); this.change(control.name, Number(input.value)); });
        show();
      } else {
        input = el('select', { id }, ...control.kind.options.map((option, index) => el('option', { value: index, text: option })));
        input.value = String(control.default);
        input.addEventListener('change', () => this.change(control.name, Number(input.value)));
      }
      const note = control.restarts ? ' (restarts the run)' : '';
      controls.append(el('label', { for: id }, el('span', { text: control.label + note }), value), input);
    }

    this.readouts = el('dl', { class: 'klab-readouts' });
    this.notice = el('p', { class: 'klab-notice', role: 'status', 'aria-live': 'polite' });

    this.plots = d.plots.map((spec) => {
      const canvas = el('canvas', { role: 'img', 'aria-label': `Plot: ${spec.title}. ${spec.y_label} against ${spec.x_label}.` });
      const legend = el('ul', { class: 'klab-legend' });
      return { spec, canvas, legend, figure: el('figure', {}, el('figcaption', { text: spec.title }), canvas, legend) };
    });

    const sources = el('p', { class: 'klab-sources' }, 'Sources: ');
    d.sources.forEach((source, index) => {
      if (index) sources.append('; ');
      sources.append(el('a', { href: new URL(`appendix/sources.html#${source.id}`, siteRoot).href, text: source.id }), ` — ${source.used_for}`);
    });
    // Material whose terms ask for a credit line (the atlas meshes) is credited in one small
    // closed block; everything else is credited by its citation above.
    const lines = [...new Set(d.sources.flatMap((source) => (CREDITS[source.id] ?? []).map((credit) => credit.line)))];
    const credits = lines.length
      ? el('details', { class: 'klab-credits' }, el('summary', { text: 'Credits' }),
        ...lines.map((line) => el('p', { text: line })),
        el('p', {}, el('a', { href: new URL('appendix/credits.html', siteRoot).href, text: 'All credits and acknowledgements' })))
      : '';

    this.replaceChildren(
      el('header', {}, el('h4', { text: d.title }), el('p', { class: 'klab-summary', text: d.summary })),
      el('div', { class: 'klab-main' }, this.view, el('div', { class: 'klab-side' }, transport, controls, this.readouts)),
      this.notice,
      el('div', { class: 'klab-plots' }, ...this.plots.map((p) => p.figure)),
      sources,
      credits,
    );
    new ResizeObserver(() => this.drawPlots()).observe(this);
    this.fitView();
    new ResizeObserver(() => { if (this.fitView()) this.refresh(); }).observe(this.view);
    // The page's theme is read once and again only when it changes: reading
    // it lays out the page, which is costly on every frame of a long chapter.
    this.dark = pageIsDark();
    new MutationObserver(() => { this.dark = pageIsDark(); this.refresh(); })
      .observe(document.documentElement, { attributes: true, attributeFilter: ['class'] });
  }

  // Tells the lab how wide its view is, when that has changed, and shapes
  // the view to the camera the lab then asks for. Returns whether the width
  // changed, after which the lab may draw another scene.
  fitView() {
    const width = this.view.clientWidth;
    if (!width || width === this.viewWidth) return false;
    this.viewWidth = width;
    this.lab.set_view_width?.(width);
    const wanted = this.lab.view ? JSON.parse(this.lab.view()) : null;
    this.view.style.aspectRatio = String(viewShape(wanted ?? this.description.camera, width));
    return true;
  }

  change(name, value) {
    try { this.lab.set(name, value); this.refresh(); } catch (error) { this.notice.textContent = String(error.message ?? error); }
  }

  advance(seconds) {
    try { this.lab.advance(seconds); this.refresh(); } catch (error) {
      this.setPlaying(false);
      this.notice.textContent = String(error.message ?? error);
    }
  }

  setPlaying(playing) {
    this.playing = playing;
    this.playButton.textContent = playing ? 'Pause' : 'Play';
    if (!playing) return;
    let last = performance.now();
    const tick = (now) => {
      if (!this.playing || !this.isConnected) return;
      this.advance(Math.min((now - last) / 1000, 0.05));
      last = now;
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }

  refresh() {
    const frame = JSON.parse(this.lab.frame());
    this.frame = frame;
    const palette = PALETTE[this.dark ? 'dark' : 'light'];
    this.palette = palette;
    for (const key of ['load', 'force', 'accent', 'velocity', 'axis']) {
      const value = palette[key];
      this.style.setProperty(`--klab-${key}`, typeof value === 'number' ? `#${value.toString(16).padStart(6, '0')}` : value);
    }
    this.clock.textContent = `t = ${frame.time.toFixed(2)} s`;
    this.readouts.replaceChildren(...frame.readouts.flatMap((r) => [
      el('dt', { text: r.label }), el('dd', { text: `${formatNumber(r.value)} ${r.unit}`.trim() }),
    ]));
    this.notice.textContent = frame.notice;
    if (frame.notice && this.playing) this.setPlaying(false);
    if (this.sceneView) {
      // A lab whose scene moves about says what must stay in view; the first
      // answer is taken at once and later ones are glided to.
      const wanted = this.lab.view ? JSON.parse(this.lab.view()) : null;
      if (wanted) {
        this.sceneView.follow(wanted, !this.followed);
        this.sceneView.gliding = this.followed === true;
        this.followed = true;
      }
      // Drawn by the frame loop below, once per display frame however many
      // times the lab changes in between.
      this.sceneView.draw(frame.scene, palette);
    }
    this.drawPlots();
    if (this.sceneView && !this.rendering) {
      this.rendering = true;
      const loop = () => { if (!this.isConnected) return; this.sceneView.render(); requestAnimationFrame(loop); };
      requestAnimationFrame(loop);
    }
  }

  drawPlots() {
    if (!this.frame) return;
    for (const plot of this.plots) {
      const data = this.frame.plots.find((p) => p.name === plot.spec.name);
      if (!data) continue;
      drawPlot(plot.canvas, plot.spec, data, this.palette);
      const keys = seriesColours(data.series);
      plot.legend.replaceChildren(...data.series.map((series, index) => {
        const role = keys[index];
        const item = el('li', { 'data-kind': series.kind, 'data-colour': role }, series.label);
        if (series.source) item.append(' (', el('a', { href: new URL(`appendix/sources.html#${series.source}`, siteRoot).href, text: series.source }), ')');
        return item;
      }));
    }
  }
}

customElements.define('kenoma-lab', KenomaLab);
