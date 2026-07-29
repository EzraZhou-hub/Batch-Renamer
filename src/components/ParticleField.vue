<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import * as THREE from "three";
import { EffectComposer } from "three/addons/postprocessing/EffectComposer.js";
import { RenderPass } from "three/addons/postprocessing/RenderPass.js";
import { UnrealBloomPass } from "three/addons/postprocessing/UnrealBloomPass.js";
import { OutputPass } from "three/addons/postprocessing/OutputPass.js";

const props = withDefaults(defineProps<{ active?: boolean }>(), { active: true });

const containerRef = ref<HTMLDivElement | null>(null);
const canvasRef = ref<HTMLCanvasElement | null>(null);

let renderer: THREE.WebGLRenderer;
let scene: THREE.Scene;
let camera: THREE.PerspectiveCamera;
let composer: EffectComposer;
let bloom: UnrealBloomPass;
let particles: THREE.Points;
let particlesGeo: THREE.BufferGeometry;
let particlesMat: THREE.PointsMaterial;

let raf = 0;
let running = false;
let ro: ResizeObserver;
const mouse = { x: 0, y: 0 };

function init() {
  const container = containerRef.value!;
  const canvas = canvasRef.value!;
  const w = container.clientWidth || 1;
  const h = container.clientHeight || 1;

  scene = new THREE.Scene();
  camera = new THREE.PerspectiveCamera(55, w / h, 0.1, 1000);
  camera.position.set(0, 0, 34);

  renderer = new THREE.WebGLRenderer({ canvas, alpha: true, antialias: true });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 1.5));
  renderer.setSize(w, h);

  // 飘浮粒子场
  const count = 650;
  const positions = new Float32Array(count * 3);
  for (let i = 0; i < count; i++) {
    positions[i * 3] = (Math.random() - 0.5) * 100;
    positions[i * 3 + 1] = (Math.random() - 0.5) * 60;
    positions[i * 3 + 2] = (Math.random() - 0.5) * 45 - 10;
  }
  particlesGeo = new THREE.BufferGeometry();
  particlesGeo.setAttribute("position", new THREE.BufferAttribute(positions, 3));
  particlesMat = new THREE.PointsMaterial({
    color: 0xffffff,
    size: 0.3,
    transparent: true,
    opacity: 0.75,
    depthWrite: false,
    sizeAttenuation: true,
  });
  particles = new THREE.Points(particlesGeo, particlesMat);
  scene.add(particles);

  // 后处理：Bloom 银白微光
  composer = new EffectComposer(renderer);
  composer.addPass(new RenderPass(scene, camera));
  bloom = new UnrealBloomPass(new THREE.Vector2(w, h), 0.6, 0.4, 0.3);
  composer.addPass(bloom);
  composer.addPass(new OutputPass());

  container.addEventListener("pointermove", onPointerMove);

  ro = new ResizeObserver(onResize);
  ro.observe(container);
}

function onPointerMove(e: PointerEvent) {
  const container = containerRef.value!;
  const rect = container.getBoundingClientRect();
  mouse.x = (e.clientX - rect.left) / rect.width - 0.5;
  mouse.y = -((e.clientY - rect.top) / rect.height - 0.5);
}

function onResize() {
  const container = containerRef.value;
  if (!container) return;
  const w = container.clientWidth || 1;
  const h = container.clientHeight || 1;
  camera.aspect = w / h;
  camera.updateProjectionMatrix();
  renderer.setSize(w, h);
  composer.setSize(w, h);
  bloom.setSize(w, h);
}

function animate(time: number) {
  if (!running) return;
  const t = time * 0.001;
  particles.rotation.y = t * 0.03 + mouse.x * 0.25;
  particles.rotation.x = mouse.y * 0.18 + Math.sin(t * 0.15) * 0.03;
  particles.position.y = Math.sin(t * 0.4) * 0.6;
  composer.render();
  raf = requestAnimationFrame(animate);
}

function start() {
  if (running) return;
  running = true;
  raf = requestAnimationFrame(animate);
}

function stop() {
  running = false;
  if (raf) cancelAnimationFrame(raf);
  raf = 0;
}

onMounted(() => {
  init();
  if (props.active) start();
});

watch(
  () => props.active,
  (a) => (a ? start() : stop()),
);

onUnmounted(() => {
  stop();
  ro?.disconnect();
  const container = containerRef.value;
  container?.removeEventListener("pointermove", onPointerMove);
  particlesGeo?.dispose();
  particlesMat?.dispose();
  composer?.dispose();
  renderer?.dispose();
});
</script>

<template>
  <div ref="containerRef" class="particle-field">
    <canvas ref="canvasRef" class="particle-field__canvas" />
  </div>
</template>

<style scoped>
.particle-field {
  position: absolute;
  inset: 0;
}
.particle-field__canvas {
  width: 100%;
  height: 100%;
  display: block;
}
</style>
