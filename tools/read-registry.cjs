// Maintainer tool. NODE_PATH can point to an existing TypeScript installation.
const ts = require("typescript")
const fs = require("node:fs")
const path = require("node:path")

function readItem(filename) {
  const item = JSON.parse(fs.readFileSync(filename, "utf8"))
  if (!item.files) return null
  const source = ts.createSourceFile("item.tsx", item.files[0].content, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX)
  const functions = {}, recipes = {}
  function object(node) {
    if (!node) return {}
    if (ts.isStringLiteralLike(node)) return node.text
    if (ts.isArrayLiteralExpression(node)) return node.elements.map(object).join(" ")
    return Object.fromEntries((node.properties || []).filter(p => p.initializer).map(p => [p.name.text, object(p.initializer)]))
  }
  for (const stmt of source.statements) {
    if (ts.isVariableStatement(stmt)) for (const decl of stmt.declarationList.declarations) {
      const expr = decl.initializer
      if (expr && ts.isCallExpression(expr) && expr.expression.getText() === "cva") {
        recipes[decl.name.text] = {base: object(expr.arguments[0]), ...object(expr.arguments[1])}
      }
    }
    if (!ts.isFunctionDeclaration(stmt) || !stmt.name || !stmt.body) continue
    const nodes = []
    function visit(node) {
      if (ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node)) {
        const attrs = {}, strings = [], cvas = []
        for (const attr of node.attributes.properties) {
          if (!ts.isJsxAttribute(attr)) continue
          const val = attr.initializer
          if (val && ts.isStringLiteral(val)) attrs[attr.name.getText()] = val.text
          if (attr.name.getText() !== "className" || !val) continue
          function classes(n) {
            if (ts.isStringLiteralLike(n)) strings.push(n.text)
            else if (ts.isCallExpression(n) && n.expression.getText() in recipes) cvas.push(n.expression.getText())
            else if (ts.isCallExpression(n) || ts.isArrowFunction(n) || ts.isJsxExpression(n) || ts.isParenthesizedExpression(n)) ts.forEachChild(n, classes)
          }
          classes(val)
        }
        delete attrs.className
        nodes.push({tag: node.tagName.getText(), attrs, classes: strings.join(" "), recipes: cvas})
      }
      ts.forEachChild(node, visit)
    }
    visit(stmt.body)
    functions[stmt.name.text] = nodes
  }
  return {functions, recipes}
}
const [directory, style] = process.argv.slice(2)
const result = {}
for (const file of fs.readdirSync(directory).filter(f => f.startsWith(style+"-") && f.endsWith(".json"))) {
  const item = readItem(path.join(directory, file))
  if (item) result[file.slice(style.length+1, -5)] = item
}
process.stdout.write(JSON.stringify(result))
