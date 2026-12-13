import * as THREE from "three";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { buildTelevision } from "./tv-model";
import { drawChannel } from "./tv-screen";

export function mountTelevision(canvas: HTMLCanvasElement, context: WebGL2RenderingContext, initial: number) {
  const face = document.createElement("canvas");
  face.width = 720;
  face.height = 510;
  const pen = face.getContext("2d");
  if (!pen) throw new Error("No canvas drawing surface");
  const texture = new THREE.CanvasTexture(face);
  texture.colorSpace = THREE.SRGBColorSpace;
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(25, 1, 0.1, 50);
  const renderer = new THREE.WebGLRenderer({ canvas, context, alpha: true, antialias: true });
  renderer.setClearColor(0, 0);
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.75));
  const abort = new AbortController();
  let environment: THREE.WebGLRenderTarget | undefined;
  let observer: ResizeObserver | undefined;
  let frame = 0, paused = false, disposed = false;
  const stop = () => {
    cancelAnimationFrame(frame);
    frame = 0;
  };
  const dispose = () => {
    if (disposed) return;
    disposed = true;
    stop();
    abort.abort();
    observer?.disconnect();
    const materials = new Set<THREE.Material>();
    scene.traverse((node) => {
      if (!(node instanceof THREE.Mesh)) return;
      node.geometry.dispose();
      for (const item of [node.material].flat()) materials.add(item);
    });
    materials.forEach((mat) => mat.dispose());
    texture.dispose();
    scene.environment = null;
    environment?.dispose();
    renderer.dispose();
  };

  try {
    const room = new RoomEnvironment();
    const pmrem = new THREE.PMREMGenerator(renderer);
    try {
      environment = pmrem.fromScene(room, 0.03, 0.1, 100, { size: 64 });
      scene.environment = environment.texture;
      scene.environmentIntensity = 0.65;
    } finally {
      pmrem.dispose();
      room.dispose();
    }
    const key = new THREE.DirectionalLight(0xfff2df, 1.28);
    key.position.set(-4, 7, 4);
    const rim = new THREE.DirectionalLight(0xffedd0, 1.48);
    rim.position.set(2, 6, -6);
    scene.add(key, rim, new THREE.HemisphereLight(0xffffff, 0xffc3a6, 0.24));
    const { cabinet, dials, props, like, star } = buildTelevision(scene, texture);
    cabinet.position.set(0.17, -0.29, 0);
    let x = 0, y = 0, goalX = 0, goalY = 0;
    let dial = -0.6 + initial * 0.81, goalDial = dial;
    let pulse = 0, last = 0;

    const draw = () => {
      cabinet.rotation.set(0.107 + y * 0.08, -0.418 + x * 0.235, -0.047 + x * 0.035 - pulse * 0.032);
      cabinet.position.y = -0.29 + pulse * 0.14;
      props.rotation.set(y * -0.051, x * -0.11, pulse * 0.03);
      star.rotation.z = 0.19 + x * 0.26 + pulse * 0.22;
      like.scale.setScalar(0.76 + 0.13 * pulse);
      dials[0].rotation.z = dial;
      dials[1].rotation.z = 0.71 - dial * 0.35;
      renderer.render(scene, camera);
    };
    const tick = (time: number) => {
      frame = 0;
      if (disposed || paused) return;
      const dt = last ? Math.min(0.05, (time - last) * 0.001) : 1 / 60;
      last = time;
      const blend = 1 - Math.exp(-17 * dt);
      x += (goalX - x) * blend;
      y += (goalY - y) * blend;
      dial += (goalDial - dial) * blend;
      pulse *= Math.exp(-10 * dt);
      draw();
      if (Math.max(Math.abs(goalX - x), Math.abs(goalY - y), Math.abs(goalDial - dial), pulse) > 0.001) {
        frame = requestAnimationFrame(tick);
      } else last = 0;
    };
    const request = () => {
      if (!disposed && !paused && !frame) frame = requestAnimationFrame(tick);
    };
    const resize = () => {
      const { clientWidth: width, clientHeight: height } = canvas;
      if (!width || !height || disposed) return;
      camera.aspect = width / height;
      camera.position.set(0, 0.055, Math.max(12.25, 17.55 / camera.aspect));
      camera.updateProjectionMatrix();
      renderer.setSize(width, height, false);
      if (!paused) draw();
    };
    const tune = (index: number, immediate: boolean) => {
      drawChannel(pen, index);
      texture.needsUpdate = true;
      const delta = -0.6 + index * 0.81 - goalDial;
      goalDial += Math.atan2(Math.sin(delta), Math.cos(delta));
      if (immediate) {
        dial = goalDial;
        pulse = 0;
      } else pulse = 1;
      request();
    };
    drawChannel(pen, initial);
    resize();
    if (typeof ResizeObserver === "function") {
      observer = new ResizeObserver(resize);
      observer.observe(canvas);
    } else {
      window.addEventListener("resize", resize, { signal: abort.signal });
    }
    return {
      tune,
      look(horizontal: number, vertical: number) {
        goalX = THREE.MathUtils.clamp(horizontal, -1, 1);
        goalY = THREE.MathUtils.clamp(vertical, -1, 1);
        request();
      },
      pause(value: boolean) {
        paused = value;
        if (paused) stop();
        else request();
      },
      dispose,
    };
  } catch (error) {
    dispose();
    throw error;
  }
}
