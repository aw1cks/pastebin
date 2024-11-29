const esbuild = require('esbuild');
const { dependencies } = require('../package.json');

// Get all dependencies as an array
const vendorDependencies = Object.keys(dependencies);

esbuild.build({
  entryPoints: vendorDependencies,
  bundle: true,
  minify: true,
  format: 'esm',
  platform: 'browser', // or 'node' depending on your use case
  outfile: 'vendor/bundle.js'
}).catch(() => process.exit(1));
