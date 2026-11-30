// **The IDE's fonts, in the sheet** (28 November 2026): the woff2 of @fontsource (OFL-1.1, pinned), latin subset, as
// data: URIs — the host serves them with the sheet, no font is fetched elsewhere. The order is fixed, so the build
// stays deterministic. Shared by `build.mjs` and `dev.mjs`.
import { readFileSync } from "node:fs";
import { join } from "node:path";

export const faces = [
  ["Chakra Petch", "chakra-petch", 500], ["Chakra Petch", "chakra-petch", 600], ["Chakra Petch", "chakra-petch", 700],
  ["IBM Plex Sans", "ibm-plex-sans", 400], ["IBM Plex Sans", "ibm-plex-sans", 600],
  ["JetBrains Mono", "jetbrains-mono", 400], ["JetBrains Mono", "jetbrains-mono", 700],
];

export function fontCss(here) {
  return faces
    .map(([family, pkgName, weight]) => {
      const woff2 = readFileSync(join(here, `node_modules/@fontsource/${pkgName}/files/${pkgName}-latin-${weight}-normal.woff2`)).toString("base64");
      return `@font-face{font-family:"${family}";font-style:normal;font-weight:${weight};font-display:swap;src:url(data:font/woff2;base64,${woff2}) format("woff2")}`;
    })
    .join("");
}
