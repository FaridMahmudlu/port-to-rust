// Runs the copied packages (TREE env var) with this directory's node_modules.
const path = require('path');
const tree = process.env.TREE;
module.exports = {
  rootDir: tree,
  testEnvironment: 'node',
  testMatch: (process.env.SUITES || 'getPatternParts,queryString,getStateFromPath,getPathFromState')
    .split(',').map((s) => `<rootDir>/core/src/__tests__/${s}.test.tsx`),
  modulePaths: [path.join(__dirname, 'node_modules')],
  moduleNameMapper: { '^@react-navigation/routers$': '<rootDir>/routers/src/index.tsx' },
  transform: { '\\.[jt]sx?$': [require.resolve('babel-jest', { paths: [__dirname] }), { configFile: path.join(__dirname, 'babel.config.js') }] },
};
