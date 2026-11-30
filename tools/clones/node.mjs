// Node's half of the clones: importing this registers the module hooks (hooks.mjs); `dist("tools/clones/teams")` is
// then the clones' roster, and any other dist module the one copy they all share.
import { register } from "node:module";

register("./hooks.mjs", import.meta.url);
export const dist = (file) => import(new URL(`../../dist/${file}.js`, import.meta.url).href);
