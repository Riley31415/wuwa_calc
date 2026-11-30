/**
 * The kit-facing API in one import: everything a resonator, weapon or echo file calls from inside a hook.
 * The engine's own modules import the file a name lives in, never this one.
 */
export * from "./reads.js";
export * from "./statwrite.js";
export * from "./stacks.js";
export * from "./queue.js";
export { maxEnergy, concerto, setConcerto, addGain, gained, forte1, forte2, forte3, forte4, forte5, setForte1, setForte2, setForte3, setForte4, setForte5, addForte1, addForte2, addForte3, addForte4, addForte5, enemyForte1, enemyForte2, enemyForte3, enemyForte4, enemyForte5, setEnemyForte1, setEnemyForte2, setEnemyForte3, setEnemyForte4, setEnemyForte5, addEnemyForte1, addEnemyForte2, addEnemyForte3, addEnemyForte4, addEnemyForte5, } from "../state/gauges.js";
export type { Gain } from "../state/gauges.js";
export { equip, equipEnemy } from "../state/setup.js";
