// Upgrade progressivo de materiais: carrega TextureSet do backend e substitui
// os maps do material quando cada arquivo chega. 
import * as THREE from 'three';

const loader = new THREE.TextureLoader();

function configureTiling(tex, texSet) {
    tex.wrapS = tex.wrapT = THREE.RepeatWrapping;
    tex.repeat.set(texSet.repeat_x, texSet.repeat_y);
    tex.anisotropy = 8; // suaviza a textura em ângulos rasos
}

/**
 * Baixa e aplica o TextureSet no material fornecido. Cada mapa é trocado
 * assim que seu arquivo chega, o usuário vê a textura aparecendo em partes.
 * Se `texSet.diffuse` for null, é no-op (material fica com o fallback).
 *
 * @param {THREE.Material} material  material já plugado numa mesh renderizando
 * @param {object} texSet            um dos slots do CourtConfig (floor_tex, etc)
 * @returns {Promise<void>}          resolve quando TODOS os maps carregaram
 */
export async function upgradeMaterialTextures(material, texSet) {
    if (!texSet || !texSet.diffuse) return;

    const jobs = [];

    if (texSet.diffuse) {
        jobs.push(loader.loadAsync(texSet.diffuse).then((t) => {
            t.colorSpace = THREE.SRGBColorSpace;
            configureTiling(t, texSet);
            if (material.map) material.map.dispose();
            material.map = t;
            material.needsUpdate = true;
        }).catch((e) => console.warn('[tex] diffuse fail', texSet.diffuse, e)));
    }

    if (texSet.normal && 'normalMap' in material) {
        jobs.push(loader.loadAsync(texSet.normal).then((t) => {
            configureTiling(t, texSet);
            if (material.normalMap) material.normalMap.dispose();
            material.normalMap = t;
            material.needsUpdate = true;
        }).catch((e) => console.warn('[tex] normal fail', texSet.normal, e)));
    }

    if (texSet.roughness && 'roughnessMap' in material) {
        jobs.push(loader.loadAsync(texSet.roughness).then((t) => {
            configureTiling(t, texSet);
            if (material.roughnessMap) material.roughnessMap.dispose();
            material.roughnessMap = t;
            material.needsUpdate = true;
        }).catch((e) => console.warn('[tex] rough fail', texSet.roughness, e)));
    }

    if (texSet.ao && 'aoMap' in material) {
        jobs.push(loader.loadAsync(texSet.ao).then((t) => {
            configureTiling(t, texSet);
            if (material.aoMap) material.aoMap.dispose();
            material.aoMap = t;
            material.aoMapIntensity = 1.0;
            material.needsUpdate = true;
        }).catch((e) => console.warn('[tex] ao fail', texSet.ao, e)));
    }

    await Promise.all(jobs);
}
