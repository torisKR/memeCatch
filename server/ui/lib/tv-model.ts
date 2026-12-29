import * as THREE from "three";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";

type Finish = THREE.Material;
type Parent = THREE.Object3D;

/** The receiver and its loose pieces share a small palette of moulded plastic. */
export function buildTelevision(scene: THREE.Scene, picture: THREE.Texture) {
  const orange = enamel(0xff5319, 0.29);
  const tangerine = enamel(0xff5214, 0.28);
  const seam = enamel(0xa63310, 0.5);
  const ivory = enamel(0xf6e7cc, 0.36);
  const ink = enamel(0x292729, 0.34);
  const graphite = enamel(0x17171d, 0.52);
  const chrome = enamel(0xe2dede, 0.22, 0.87);
  const yellow = enamel(0xffae0b, 0.29);
  const candy = enamel(0xff472d, 0.2);

  const cabinet = new THREE.Group();
  cabinet.name = "receiver";
  scene.add(cabinet);
  // Deep rear housing, separation line and inset side louvers.
  box(cabinet, orange, [4.26, 2.84, 1.94], [0, 0, -0.15], 0.44);
  box(cabinet, seam, [4.29, 2.86, 0.04], [0, 0, 0.23], 0.42);
  box(cabinet, tangerine, [4.34, 2.92, 1.03], [0, 0, 0.65], 0.46);
  for (let i = 0; i < 6; i++) {
    box(cabinet, seam, [0.032, 0.065, 0.68], [2.13, 0.47 - 0.14 * i, -0.28], 0.028);
  }

  // Screen surround. Each surface has a different rolled edge so light
  // catches on both the ivory trim and the inner black gasket.
  const surround = new THREE.Group();
  surround.scale.set(0.935, 0.951, 1);
  cabinet.add(surround);
  box(surround, seam, [3.35, 2.49, 0.15], [-0.354, -0.01, 1.155], 0.44);
  box(surround, ivory, [3.29, 2.43, 0.195], [-0.354, 0.012, 1.21], 0.436);
  box(surround, ink, [3.10, 2.247, 0.175], [-0.354, 0.017, 1.286], 0.389);
  box(surround, graphite, [2.978, 2.13, 0.13], [-0.354, 0.017, 1.337], 0.356);
  const glass = new THREE.Mesh(curvedScreen(2.89, 2.035, 0.355),
    new THREE.MeshBasicMaterial({ map: picture, toneMapped: false }));
  glass.position.set(-0.354, 0.017, 1.403);
  glass.name = "screen";
  surround.add(glass);

  // Two knobs, a separate rotation axis for each raised index mark.
  const dials = [0.76, 0.04].map((y, index) => {
    const unit = new THREE.Group();
    unit.name = index ? "volume" : "tuner";
    unit.position.set(1.655, y, 1.142);
    cabinet.add(unit);
    const r = index ? 0.252 : 0.309;
    disc(unit, seam, r + 0.055, 0.083, 0);
    disc(unit, graphite, r + 0.019, 0.10, 0.041);
    disc(unit, chrome, r, 0.14, 0.11);
    disc(unit, ivory, r - 0.017, 0.12, 0.159);
    const needle = new THREE.Group();
    unit.add(needle);
    box(needle, ink, [0.088, r * 1.59, 0.043], [0, 0.01, 0.225], 0.032);
    box(needle, graphite, [0.032, r * 1.3, 0.021], [0, 0.01, 0.25], 0.015);
    return needle;
  });
  for (let i = 0; i < 5; i++) {
    const y = -0.475 - i * 0.115;
    box(cabinet, seam, [0.626, 0.084, 0.05], [1.645, y, 1.159], 0.042);
    box(cabinet, ink, [0.555, 0.043, 0.031], [1.645, y + 0.008, 1.174], 0.021);
  }
  for (const side of [-1, 1]) {
    // The two feet are short, flared and inset behind the face.
    const foot = new THREE.Mesh(new THREE.CylinderGeometry(0.27, 0.222, 0.54, 24), ink);
    foot.position.set(side * 1.435, -1.54, 0.38);
    foot.rotation.z = 0.24 * side;
    cabinet.add(foot);
  }
  const mast = new THREE.Group();
  mast.position.set(-0.3, 1.399, -0.08);
  cabinet.add(mast);
  ball(mast, ink, 0.40, 0, -0.025, 0).scale.set(1, 0.62, 0.79);
  for (const side of [-1, 1]) {
    const base = new THREE.Vector3(0.1 * side, 0.1, 0);
    const tip = new THREE.Vector3(side < 0 ? -1.036 : 0.871, side < 0 ? 1.02 : 1.28, -0.06);
    const sleeve = base.clone().lerp(tip, 0.42);
    tube(mast, ink, base, sleeve, 0.061);
    tube(mast, chrome, sleeve, tip, 0.04);
    ball(mast, ink, 0.113, tip.x, tip.y, tip.z);
  }

  // Large punctuation, as if the reaction had escaped from the screen.
  const props = new THREE.Group();
  scene.add(props);
  const burst = (x: number, y: number, z: number, size: number, roll: number, finish: Finish) => {
    const s = new THREE.Shape();
    s.moveTo(0, 0.545);
    for (let i = 0; i < 4; i++) {
      const a = i * Math.PI / 2;
      const point = (u: number, v: number): [number, number] => [
        u * Math.cos(a) + v * Math.sin(a), v * Math.cos(a) - u * Math.sin(a),
      ];
      s.bezierCurveTo(...point(0.107, 0.16), ...point(0.16, 0.107), ...point(0.545, 0));
    }
    return sticker(props, s, finish, x, y, z, size, roll);
  };
  const star = burst(-2.83, 1.35, 0.5, 0.945, 0.19, yellow);
  burst(-3.36, 0.83, -0.21, 0.375, 0.22, yellow);
  burst(2.84, -0.9, 1, 0.54, -0.13, orange);
  const heart = new THREE.Shape();
  heart.moveTo(0, -0.45);
  heart.bezierCurveTo(-0.075, -0.4, -0.50, -0.106, -0.50, 0.16);
  heart.bezierCurveTo(-0.50, 0.427, -0.2, 0.555, 0, 0.283);
  heart.bezierCurveTo(0.20, 0.555, 0.50, 0.427, 0.50, 0.16);
  heart.bezierCurveTo(0.50, -0.106, 0.075, -0.4, 0, -0.45);
  const like = sticker(props, heart, candy, -2.66, -0.73, 1.05, 0.76, 0.29);
  like.rotation.y = 0.62;

  const laugh = new THREE.Group();
  laugh.name = "LOL";
  props.add(laugh);
  const ell = new THREE.Shape();
  ell.moveTo(-0.23, 0.33);
  ell.lineTo(-0.23, -0.33);
  ell.lineTo(0.23, -0.33);
  ell.lineTo(0.23, -0.17);
  ell.lineTo(-0.05, -0.17);
  ell.lineTo(-0.05, 0.33);
  ell.closePath();
  const oh = new THREE.Shape();
  oh.absellipse(0, 0, 0.3, 0.34, 0, Math.PI * 2, false, 0);
  const hole = new THREE.Path();
  hole.absellipse(0, 0, 0.138, 0.19, 0, Math.PI * 2, true, 0);
  oh.holes.push(hole);
  sticker(laugh, ell, orange, -0.66, 0, 0, 0.95, 0.055, 0.035);
  sticker(laugh, oh, yellow, 0, 0.035, 0.06, 1, 0, 0.035);
  sticker(laugh, ell, orange, 0.65, -0.015, 0, 0.92, -0.09, 0.035);
  laugh.position.set(2.48, 1.79, 0.5);
  laugh.rotation.z = 0.22;
  return { cabinet, dials, like, star, props };
}

function enamel(color: number, roughness: number, metalness = 0.025) {
  return new THREE.MeshStandardMaterial({ color, roughness, metalness });
}

function box(parent: Parent, material: Finish, [w, h, d]: number[], position: [number, number, number], r: number) {
  // Build at full radius, then compress just the depth of shallow pieces.
  const depth = Math.max(d, 2 * r);
  const mesh = new THREE.Mesh(new RoundedBoxGeometry(w, h, depth, r > 0.15 ? 6 : 2, r), material);
  mesh.scale.z = d / depth;
  mesh.position.set(...position);
  parent.add(mesh);
  return mesh;
}

function disc(parent: Parent, material: Finish, r: number, depth: number, z: number) {
  const mesh = new THREE.Mesh(new THREE.CylinderGeometry(r, r, depth, 48), material);
  mesh.rotation.x = Math.PI / 2;
  mesh.position.z = z;
  parent.add(mesh);
}

function tube(parent: Parent, material: Finish, from: THREE.Vector3, to: THREE.Vector3, r: number) {
  const axis = to.clone().sub(from);
  const mesh = new THREE.Mesh(new THREE.CylinderGeometry(r, r, axis.length(), 16), material);
  mesh.position.copy(from).lerp(to, 0.5);
  mesh.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), axis.normalize());
  parent.add(mesh);
}

function ball(parent: Parent, material: Finish, r: number, x: number, y: number, z: number) {
  const mesh = new THREE.Mesh(new THREE.SphereGeometry(r, 24, 16), material);
  mesh.position.set(x, y, z);
  parent.add(mesh);
  return mesh;
}

function sticker(parent: Parent, shape: THREE.Shape, material: Finish, x: number, y: number, z: number,
  size: number, angle: number, bevel = 0.065) {
  const geometry = new THREE.ExtrudeGeometry(shape, {
    depth: 0.165, curveSegments: 10, bevelThickness: bevel, bevelSize: bevel, bevelSegments: 5,
  });
  geometry.center();
  const mesh = new THREE.Mesh(geometry, material);
  mesh.position.set(x, y, z);
  mesh.rotation.set(-0.15, -0.28, angle);
  mesh.scale.setScalar(size);
  parent.add(mesh);
  return mesh;
}

/** Round off the four corners and bow the glass towards the viewer. */
export function curvedScreen(width: number, height: number, radius: number) {
  const geometry = new THREE.PlaneGeometry(width, height, 44, 32);
  const { position, uv } = geometry.attributes;
  for (let i = 0; i < position.count; i++) {
    const x = position.getX(i), y = position.getY(i);
    const dx = Math.max(0, Math.abs(x) - width / 2 + radius);
    const dy = Math.max(0, Math.abs(y) - height / 2 + radius);
    const inset = Math.min(1, radius / Math.max(1e-6, Math.hypot(dx, dy))) - 1;
    const px = x + Math.sign(x) * inset * dx, py = y + Math.sign(y) * inset * dy;
    const bow = (1 - (2 * px / width) ** 2) * (1 - (2 * py / height) ** 2);
    position.setXYZ(i, px, py, 0.133 * bow);
    uv.setXY(i, px / width + 0.5, py / height + 0.5);
  }
  geometry.computeVertexNormals();
  return geometry;
}
