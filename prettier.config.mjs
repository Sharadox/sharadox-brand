import { configuration } from "@sharadox/prettier-configuration-web-library/configuration";

/** The organization's configuration; SVGs (the generator's output) are formatted as HTML. */
const brandConfiguration = { ...configuration, overrides: [{ files: "*.svg", options: { parser: "html" } }] };

export default brandConfiguration;
