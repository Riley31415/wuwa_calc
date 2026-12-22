import { register } from "node:module";

register("./hooks.mjs", import.meta.url);
export const dist = (file) => import(new URL(`../../dist/${file}.js`, import.meta.url).href);
