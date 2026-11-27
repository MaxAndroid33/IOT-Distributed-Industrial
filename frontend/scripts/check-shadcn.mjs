import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const packageJson = JSON.parse(fs.readFileSync(path.join(root, "package.json"), "utf8"));
const components = JSON.parse(fs.readFileSync(path.join(root, "components.json"), "utf8"));

const requiredDependencies = [
  "class-variance-authority",
  "clsx",
  "tailwind-merge",
  "tailwindcss",
];

const dependencies = { ...packageJson.dependencies, ...packageJson.devDependencies };
for (const dependency of requiredDependencies) {
  if (!dependencies[dependency]) {
    throw new Error(`Missing shadcn prerequisite: ${dependency}`);
  }
}

if (!components.aliases?.components || !components.aliases?.utils || !components.tailwind?.css) {
  throw new Error("components.json must define component aliases and the Tailwind stylesheet");
}

if (!fs.existsSync(path.join(root, components.tailwind.css))) {
  throw new Error(`Tailwind stylesheet not found: ${components.tailwind.css}`);
}

console.log("Shadcn prerequisites verified");
