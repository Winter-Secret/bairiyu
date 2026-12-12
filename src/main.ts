import * as THREE from 'three';

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x10141c);
const camera = new THREE.PerspectiveCamera(60, window.innerWidth / window.innerHeight, 0.1, 200);
camera.position.set(0, 2, 5);

const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setSize(window.innerWidth, window.innerHeight);
document.body.appendChild(renderer.domElement);

const light = new THREE.DirectionalLight(0xffffff, 1.5);
light.position.set(4, 8, 4);
scene.add(light, new THREE.AmbientLight(0xffffff, 0.4));

const box = new THREE.Mesh(new THREE.BoxGeometry(1, 1, 1), new THREE.MeshStandardMaterial({ color: 0xf59e0b }));
scene.add(box);

function animate(): void {
requestAnimationFrame(animate);
box.rotation.y += 0.01;
renderer.render(scene, camera);
}
animate();
