# TypeScript standards for talkr's frontend

Research for a new TypeScript section of `CODING_STANDARDS.md`. It is the TypeScript counterpart of `docs/research/coding-principles.md`. Researched 2026-12-04.

**Scope and stance.** talkr's UI is React + TypeScript built by Vite inside Tauri 2. Biome lints and formats it, `tsc` type-checks it, and the types that cross the Tauri IPC boundary are generated from Rust. The same split as the Rust side applies: `CODING_STANDARDS.md` is read by a code-review agent and holds only judgement calls. Anything `tsc` or Biome can check goes into `tsconfig.json` / `biome.json`, the way Clippy lints went into ADR 0004.

**Method.** Each claim was traced to the source that owns it: the TypeScript tsconfig reference, Handbook and 6.0 release notes; Google's TypeScript Style Guide; typescript-eslint's rule pages and the source of its shared configs; Biome's rule pages, rule-sources table, domains page and v2 announcement; react.dev; the Vite docs and the `create-vite` react-ts template; Tauri 2 docs; and *Effective TypeScript* (2nd ed.) through the "Things to Remember" lists the author publishes at <https://github.com/danvk/effective-typescript>. Pages were downloaded and converted to text, then quoted from that text. Biome group, recommended status and "Same as" mappings were parsed from the rules table at <https://biomejs.dev/linter/rules/> (723 JavaScript/TypeScript rules).

**Verified versions (npm registry, 2026-12-04).** TypeScript 7.0.2, `@biomejs/biome` 2.6.10, typescript-eslint 8.74.0. The proposed `tsconfig.json` and `biome.json` below were run with `tsc` 7.0.2 and `biome lint` 2.6.10 on a throwaway React project. Deliberately bad code tripped every rule listed, idiomatic code (exhaustive `switch` with `never`, `catch (error: unknown)`, `void promise`) passed clean, and neither tool warned about an unknown option or rule.

**Unverified or partly verified** items are marked **[unverified]** inline.

Each section gives: (1) what the sources say, (2) the classification, **Tool** (tsconfig or Biome rule) or **Judgement** (`CODING_STANDARDS.md`), and (3) gaps where Biome has no equivalent of a typescript-eslint rule.

---

## 1. `any`, `unknown` and narrowing

1. **Sources.**
   - Google: "`any` is dangerous - it can mask severe programming errors, and its use undermines the value of having static types in the first place." Instead, "Provide a more specific type", "Use `unknown`", or "Suppress the lint warning and document why" (<https://google.github.io/styleguide/tsguide.html#any-type>). `unknown` "expresses the concept and is much safer as it does not allow dereferencing arbitrary properties" (#using-unknown-over-any).
   - typescript-eslint `no-explicit-any`: `any` "is a dangerous 'escape hatch' from the type system… generally best used only as a last resort or when prototyping code" (<https://typescript-eslint.io/rules/no-explicit-any/>). `no-unsafe-assignment` exists because "the any type can sometimes leak into your codebase… particularly if it leaks in from an external library" (<https://typescript-eslint.io/rules/no-unsafe-assignment/>).
   - *Effective TypeScript* Item 43 "Use the Narrowest Possible Scope for `any` Types", Item 45 "Hide Unsafe Type Assertions in Well-Typed Functions", Item 46 "Use unknown Instead of `any` for Values with an Unknown Type" (<https://github.com/danvk/effective-typescript>).
   - Handbook: narrowing with `typeof`, `instanceof`, `in` and type predicates (<https://www.typescriptlang.org/docs/handbook/2/narrowing.html>).
2. **Classification.**
   - **Tool.** `strict` (includes `noImplicitAny`). Biome `suspicious/noExplicitAny` (recommended, default severity *warning*; "Same as @typescript-eslint/no-explicit-any"), `suspicious/noImplicitAnyLet` (recommended), `suspicious/noEvolvingTypes` (not recommended).
   - **Judgement.** Narrow `unknown` at the boundary where it enters (IPC, `JSON.parse`, `localStorage`, `catch`), not deep inside.
3. **Gap.** Biome has no equivalent of typescript-eslint's type-aware `no-unsafe-assignment`, `no-unsafe-member-access`, `no-unsafe-call` or `no-unsafe-argument`. The rule-sources table maps none of them. Only `no-unsafe-return` has an equivalent, `nursery/noUnsafeReturn`, added in v2.6.3. So an `any` coming *from a dependency's types* is not caught by Biome. The reviewer catches it, along with the generated IPC types (§13), which keep `any` off the most important boundary.

## 2. Type assertions (`as`) and non-null `!`

1. **Sources.**
   - Google: "Type assertions (`x as SomeType`) and non-nullability assertions (`y!`) are unsafe. Both only silence the TypeScript compiler, but do not insert any runtime checks." "You should not use type and non-nullability assertions without an obvious or explicit reason", and when you do, "add clarification to explain why" (`// x is a Foo, because ...`) (<https://google.github.io/styleguide/tsguide.html#type-and-non-nullability-assertions>). Use `as`, never angle brackets (#type-assertion-syntax). For double assertions, "Use `unknown` (instead of `any` or `{}`) as the intermediate type" (#double-assertions).
   - Handbook: "it's important to only use ! when you know that the value can't be null or undefined" (<https://www.typescriptlang.org/docs/handbook/2/everyday-types.html#non-null-assertion-operator-postfix->).
   - typescript-eslint `no-non-null-assertion` (in `strict`): "Using assertions to tell the type system new information is often a sign that code is not fully type-safe" (<https://typescript-eslint.io/rules/no-non-null-assertion/>).
   - *Effective TypeScript* Item 9 "Prefer Type Annotations to Type Assertions"; Item 45 "When you need to use one, hide it inside a function with a correct signature… explain why your type assertions are valid."
2. **Classification.**
   - **Tool.** Biome `style/noNonNullAssertion` (recommended, *warning*) and `suspicious/noNonNullAssertedOptionalChain` (recommended). Raise the first to `error`. `erasableSyntaxOnly` rejects `<T>x` assertions (tsconfig reference, "`<prefix>`-style type assertions").
   - **Judgement.** Every `as T` outside a validation function has a comment saying why it holds. Prefer `satisfies` or an annotation (`const x: T = …`) when the goal is checking, not overriding.
3. **Gap.** typescript-eslint's `consistent-type-assertions` (option `assertionStyle: "never"`) can ban `as` outright. Biome has no equivalent, so `as` stays a review item. Biome's `nursery/noUselessTypeAssertion` maps `no-unnecessary-type-assertion`.

## 3. Discriminated unions and exhaustive `switch`

1. **Sources.**
   - Handbook: "When every type in a union contains a common property with literal types, TypeScript considers that to be a discriminated union." Exhaustiveness: "no type is assignable to `never`… you can use narrowing and rely on `never` turning up to do exhaustive checking in a switch statement" (<https://www.typescriptlang.org/docs/handbook/2/narrowing.html#exhaustiveness-checking>).
   - *Effective TypeScript* Item 29 "Prefer Types That Always Represent Valid States", Item 34 "Prefer Unions of Interfaces to Interfaces with Unions", Item 59 "Use `never` Types to Perform Exhaustiveness Checking".
   - typescript-eslint `switch-exhaustiveness-check`: "if the union type or the enum changes, it's easy to forget to modify the cases". It is type-aware and **not in any shared config** (checked against the `strict-type-checked` source). Its option `considerDefaultExhaustiveForUnions` defaults to `false`.
2. **Classification.**
   - **Tool.** `noFallthroughCasesInSwitch` and `noImplicitReturns` (tsconfig). Biome `nursery/useExhaustiveSwitchCases` ("Same as @typescript-eslint/switch-exhaustiveness-check", types domain, nursery since v2.0.0). By default it only reports a switch with no `default`; `requireExplicitCase: true` also checks switches that have one. Biome `suspicious/noFallthroughSwitchClause` (recommended) duplicates the tsconfig flag.
   - **Judgement.** State with a lifecycle (the Overlay mirroring Dictation state, Model download progress) is a discriminated union on a `kind` field, never a bag of booleans and optional fields. A `switch` on it ends in `default: return assertNever(x)` or has no `default`, so adding a variant is a compile error.
   - This mirrors the Rust rule **Make illegal states unrepresentable**.

## 4. `readonly` and immutability

1. **Sources.**
   - Google: "Mark properties that are never reassigned outside of the constructor with the `readonly` modifier" (#use-readonly). "`export let` is not allowed" (#mutable-exports).
   - *Effective TypeScript* Item 14 "Use `readonly` to Avoid Errors Associated with Mutation".
   - typescript-eslint `prefer-readonly-parameter-types` (not in any preset): "Mutating function arguments can lead to confusing, hard to debug behavior" (<https://typescript-eslint.io/rules/prefer-readonly-parameter-types/>).
   - React: "Props and state are immutable", "Return values and arguments to Hooks are immutable", "Values are immutable after being passed to JSX" (<https://react.dev/reference/rules/components-and-hooks-must-be-pure>).
2. **Classification.**
   - **Tool.** Biome `style/useReadonlyClassProperties` ("Same as @typescript-eslint/prefer-readonly"), `style/noParameterAssign`, `style/useConst` (recommended), `correctness/noReactPropAssignments` (React domain, not recommended).
   - **Judgement.** Props, IPC payload types and shared state use `readonly` fields and `readonly T[]`. Update by copy (`{ ...s, x }`, `toSorted`), never by mutation.
3. **Gap.** Biome has no `prefer-readonly-parameter-types`. typescript-eslint itself leaves that rule out of its presets because it is noisy.

## 5. Errors: throwing, result types, `catch`

1. **Sources.**
   - Google: "only throw (subclasses of) `Error`" because "stack traces are only populated if the thrown value is an `Error`". The restriction "extends to all APIs that may throw their arguments, including `Promise.reject`". "Prefer throwing exceptions over ad-hoc error-handling approaches (such as passing an error container reference type, or returning an object with an error property)". "When catching errors, code *should* assume that all thrown errors are instances of `Error`" (<https://google.github.io/styleguide/tsguide.html#exception-handling>).
   - tsconfig `useUnknownInCatchVariables` (in `strict` since 4.4): "you cannot guarantee that the object being thrown is a Error subclass ahead of time" (<https://www.typescriptlang.org/tsconfig/#useUnknownInCatchVariables>).
   - typescript-eslint `only-throw-error` (recommended-type-checked), `prefer-promise-reject-errors`, and `use-unknown-in-catch-callback-variable` (strict-type-checked), which types `.catch(err => …)` as `unknown`.
   - Tauri 2: "If the command returns an error, the promise will reject". Errors must implement `serde::Serialize` (<https://v2.tauri.app/develop/calling-rust/#error-handling>). So what `invoke` rejects with is the serialized Rust error enum, not a JS `Error`.
2. **Classification.**
   - **Tool.** `strict` gives `catch (e)` the type `unknown`; this was verified (`e.message` → TS18046). Biome `style/useThrowOnlyError` ("Inspired from @typescript-eslint/only-throw-error"; syntactic, not type-aware), `complexity/noUselessCatch` (recommended), `suspicious/useErrorMessage`, and `nursery/usePromiseRejectErrors`.
   - **Judgement.** Throw for bugs and unexpected failures. Expected outcomes the UI must branch on (permission denied vs. device disconnected) come from the generated IPC error union and are handled as values. Narrow `catch` values with `instanceof Error` or the generated error type's guard before reading them. Wrap re-thrown errors with `new Error(msg, { cause })`.
   - Google's stance against error containers conflicts with Result-style returns. The conflict goes away for talkr: the Rust side already returns a typed error enum, so the TS side keeps it as data at the IPC boundary and doesn't invent a Result library.
3. **Gap.** Biome has no `use-unknown-in-catch-callback-variable`, so `.catch((e) => e.message)` compiles with `e: any`. Prefer `try`/`await`/`catch` (where `strict` applies) over `.catch` callbacks.

## 6. Enums vs union literals

1. **Sources.**
   - Handbook: enums are "not a type-level addition to JavaScript but something added to the language and runtime… maybe hold off on using unless you are sure" (<https://www.typescriptlang.org/docs/handbook/2/everyday-types.html>). "In modern TypeScript, you may not need an enum when an object with `as const` could suffice" (<https://www.typescriptlang.org/docs/handbook/enums.html>).
   - tsconfig `erasableSyntaxOnly` rejects "`enum` declarations", "namespaces and modules with runtime code" and "parameter properties in classes".
   - *Effective TypeScript* Item 72 "Prefer ECMAScript Features to TypeScript Features": enums and parameter properties are "historical exceptions"; "avoid nonstandard features".
   - Google allows plain `enum` but says "Code *must not* use `const enum`" (#const-enums). Vite: Oxc "doesn't support certain features like const enum"; set `isolatedModules: true` (<https://vite.dev/guide/features#isolatedmodules>).
   - Source disagreement: Google permits `enum`, while the Handbook, Vite's template and Vanderkam steer away. talkr's Rust-generated types should be unions anyway, so the stricter choice costs nothing.
2. **Classification.** **Tool.** `erasableSyntaxOnly` (verified: `enum` → TS1294), Biome `style/noEnum`, `style/noNamespace`, `style/noParameterProperties`, and `suspicious/noConstEnum` (recommended).

## 7. `interface` vs `type`

1. **Sources.**
   - Handbook: "If you would like a heuristic, use `interface` until you need to use features from `type`" (<https://www.typescriptlang.org/docs/handbook/2/everyday-types.html#differences-between-type-aliases-and-interfaces>).
   - Google: "when declaring types for objects, use interfaces instead of a type alias" (#prefer-interfaces-over-type-literal-aliases).
   - typescript-eslint `consistent-type-definitions` defaults to `interface` ("the prevailing, most common style"). It notes that interfaces merge across same-name declarations and type aliases don't.
   - *Effective TypeScript* Item 13: "For projects without an established style, prefer `interface` to `type` for object types."
2. **Classification.** **Tool.** Biome `style/useConsistentTypeDefinitions` (default style `interface`; not recommended). Verified: it leaves unions declared with `type` alone. Biome `suspicious/noUnsafeDeclarationMerging` (recommended).
3. **Caveat.** Generated IPC types are emitted as `type` or `interface` according to the generator's choice. Exclude the generated file from Biome rather than fight it.

## 8. `null` vs `undefined`, optional properties

1. **Sources.**
   - Google: "there is no general guidance to prefer one over the other". "Type aliases *must not* include `|null` or `|undefined`". "Code should deal with null values close to where they arise" (#undefined-and-null, #nullableundefined-type-aliases).
   - *Effective TypeScript* Item 32 "Avoid Including `null` or `undefined` in Type Aliases", Item 33 "Push Null Values to the Perimeter of Your Types", Item 37 "Limit the Use of Optional Properties".
   - tsconfig `exactOptionalPropertyTypes`: "`colorThemeOverride: undefined` is not the same as `colorThemeOverride` not being defined".
2. **Classification.**
   - **Tool.** `exactOptionalPropertyTypes` (verified: `{ name: undefined }` for `name?: string` → TS2375). `noUncheckedIndexedAccess` (already planned; verified: `arr[0]` is `number | undefined`).
   - **Judgement.** Prefer `undefined` (what optional fields, `Map.get` and `Array.find` already produce). Use `null` only where an API (DOM, serde's `Option` → `null`) dictates it. Absence is resolved at the boundary, not threaded through layers.
   - **[unverified]** The serde/generator detail: whether Rust `Option<T>` arrives as `null` or as a missing field depends on the generator's settings. Check it when the generator is chosen.

## 9. Modules and exports

1. **Sources.**
   - Google: "Use named exports in all code… Do not use default exports" because "Default exports provide no canonical name" (#exports). Prefer modules over `namespace` (#use-modules-not-namespaces). "Use `export type` when re-exporting a type" (#export-type).
   - Biome `noDefaultExport`: "Default exports cannot be easily discovered inside an editor… the module that imports the default export must choose a name" (<https://biomejs.dev/linter/rules/no-default-export/>).
   - tsconfig `verbatimModuleSyntax` (5.0): "any imports or exports without a type modifier are left around. Anything that uses the type modifier is dropped entirely" (<https://www.typescriptlang.org/tsconfig/#verbatimModuleSyntax>). It implies `isolatedModules`. The Vite react-ts template enables it (<https://github.com/vitejs/vite/blob/main/packages/create-vite/template-react-ts/tsconfig.app.json>).
   - `noUncheckedSideEffectImports` is now on by default (TypeScript 6.0 release notes).
2. **Classification.**
   - **Tool.** Biome `style/noDefaultExport` (with an override for `vite.config.ts`, which must default-export), `style/useImportType` and `style/useExportType` (both recommended), `performance/noBarrelFile`, `performance/noReExportAll`, `style/noCommonJs`, and `suspicious/noImportCycles`.
   - **Judgement.** One module per concern. Import from the defining file, not through an `index.ts` re-export layer.

## 10. Naming

1. **Sources.**
   - Google: UpperCamelCase for "class / interface / type / enum / decorator / type parameters"; lowerCamelCase for "variable / parameter / function / method / property / module alias"; CONSTANT_CASE for "global constant values" (#rules-by-identifier-type). "Do not mark interfaces specially (`IMyInterface`…)". "Do not use trailing or leading underscores for private properties or methods" (#naming-style).
   - *Effective TypeScript* Item 41 "Name Types Using the Language of Your Problem Domain".
2. **Classification.**
   - **Tool.** Biome `style/useNamingConvention` (inspired by `@typescript-eslint/naming-convention`; not recommended). Its defaults match Google's. Verified: a function-local `MAX_ITEMS` is flagged, because only module-level constants may be CONSTANT_CASE. `style/useFilenamingConvention`'s defaults accept kebab-case and a PascalCase file named after its export (`TranscriptView.tsx`).
   - **Judgement.** Use `GLOSSARY.md` names (`Transcript`, `Dictation`, `Hotkey`, `Overlay`), never their *Avoid* synonyms. This is the TS twin of the Rust rule.

## 11. Async and promises

1. **Sources.**
   - typescript-eslint `no-floating-promises` (recommended-type-checked): "Floating Promises can cause several issues, such as improperly sequenced operations, ignored Promise rejections". Handle one by `await`, `return`, `.catch`, `.then` with two arguments, or `void` (<https://typescript-eslint.io/rules/no-floating-promises/>).
   - typescript-eslint `no-misused-promises` (recommended-type-checked) forbids "providing Promises to logical locations such as if statements". Its `checksVoidReturn.attributes` also flags passing "a `() => Promise<void>` to a `() => void` parameter or JSX attribute".
   - *Effective TypeScript* Item 27 "Use async Functions Instead of Callbacks to Improve Type Flow".
2. **Biome's current status (2.6.10).**
   - `nursery/noFloatingPromises` ("Same as @typescript-eslint/no-floating-promises", since v2.0.0), `nursery/noMisusedPromises` (since v2.1.0) and `nursery/useAwaitThenable` (since v2.3.9) all exist. They belong to the **types** domain, which turns on "the Biome Scanner… and… the type inference engine" (<https://biomejs.dev/linter/domains/#types>). Biome infers types itself and does not call `tsc`.
   - They are *nursery*: "experimental and the behavior can change at any time". Their default severity is *information*, so they must be set to `error` by hand.
   - Biome's v2 announcement: "noFloatingPromises… can detect floating promises in about 75% of the cases that would be detected by using typescript-eslint" (<https://biomejs.dev/blog/biome-v2/>). No newer figure was found.
   - Observed in the verification project:
     - `noFloatingPromises` caught an un-awaited `invoke(…)` inside a `useEffect` body and a bare `p.then(fn)`.
     - `noMisusedPromises` did **not** flag `onClick={async () => { await invoke(…) }}` or `onClick={() => invoke(…)}`. typescript-eslint's `checksVoidReturn.attributes` documents flagging exactly that.
3. **Classification.**
   - **Tool.** Enable the three nursery rules at `error`. Pin the Biome version, since nursery behaviour can change between releases.
   - **Judgement.** Event handlers that start async work call a named function and handle its rejection, either `void start()` where `start` catches internally or an explicit `.catch`. Inline async arrows in JSX props are not allowed.
4. **Gap.** No Biome equivalent was found for `return-await`, `require-await` (Biome's `useAwait` is not type-aware), `no-confusing-void-expression`, `restrict-template-expressions`, `strict-boolean-expressions` (Biome has a nursery `useStrictBooleanExpressions`, "inspired"), or the `no-unsafe-*` family. If this gap matters, the documented option is to run typescript-eslint with only `no-floating-promises` and `no-misused-promises` alongside Biome. The cost is a second linter and ESLint's type-aware performance hit ("This rule requires type information to run, which comes with performance tradeoffs").

## 12. React

1. **Sources.**
   - Rules of Hooks: "Only call Hooks at the top level", "Only call Hooks from React functions" (<https://react.dev/reference/rules/rules-of-hooks>).
   - Purity: "Components and Hooks must be idempotent", "Side effects must run outside of render" (<https://react.dev/reference/rules/components-and-hooks-must-be-pure>).
   - "You Might Not Need an Effect", recap (<https://react.dev/learn/you-might-not-need-an-effect>):
     - "If you can calculate something during render, you don't need an Effect."
     - "To cache expensive calculations, add useMemo instead of useEffect."
     - "To reset the state of an entire component tree, pass a different key to it."
     - "Code that runs because a component was displayed should be in Effects, the rest should be in events."
     - "You can fetch data with Effects, but you need to implement cleanup to avoid race conditions."
   - `eslint-plugin-react-hooks` recommended now includes React Compiler rules such as `set-state-in-effect`, `refs`, `purity`, `immutability` and `static-components` (<https://react.dev/reference/eslint-plugin-react-hooks>).
2. **Biome.** The React domain is "Enabled when the following dependencies are declared: react: >=16.0.0", so its recommended rules switch on automatically. They include:
   - `correctness/useHookAtTopLevel` ("Same as react-hooks/rules-of-hooks")
   - `correctness/useExhaustiveDependencies` ("Same as react-hooks/exhaustive-deps")
   - `correctness/noComponentHookFactories`
   - `correctness/useJsxKeyInIterable`
   - `suspicious/noArrayIndexKey`
   - `security/noDangerouslySetInnerHtml`

   All of these fired in the verification project. Worth adding by hand: `correctness/noReactPropAssignments` (the `immutability` analogue).
3. **Gap.** Biome has no equivalent of `set-state-in-effect`, `refs` or `purity`. A `useEffect` that only copies props into state passed all rules, including nursery `useReactCompiler` (v2.5.8). The "You might not need an Effect" checks are therefore **Judgement**.

## 13. Generated Rust↔TS types (talkr-specific)

1. **Sources.**
   - *Effective TypeScript* Item 42 "Avoid Types Based on Anecdotal Data" and Item 58 "Consider Codegen as an Alternative to Complex Types". From Item 74: "If you have another specification for your types (e.g., a schema), use that as the source of truth."
   - Tauri: return values "are serialized to JSON when the response is sent to the frontend".
2. **Classification.** **Judgement.**
   - The generated file is the only definition of IPC payload and error types. Never hand-write or widen them, and never `as`-cast an `invoke` result to a hand-written type.
   - The generated file is excluded from Biome via `files.includes` negation and is never edited by hand.

---

## Recommended tsconfig flags

TypeScript 6.0 made `strict` default to `true` and `noUncheckedSideEffectImports` default to `true`, and set `types` to default to `[]` (<https://www.typescriptlang.org/docs/handbook/release-notes/typescript-6-0.html>). Set them explicitly anyway, so the config doesn't depend on the compiler version. The `create-vite` react-ts template already sets `verbatimModuleSyntax`, `erasableSyntaxOnly`, `noFallthroughCasesInSwitch`, `noUnusedLocals`, `noUnusedParameters`, `moduleDetection: "force"` and `skipLibCheck`.

```jsonc
{
  "compilerOptions": {
    "strict": true,                          // noImplicitAny, strictNullChecks, useUnknownInCatchVariables, …
    "noUncheckedIndexedAccess": true,        // arr[i] / record[k] include undefined
    "exactOptionalPropertyTypes": true,      // `x?: T` doesn't accept explicit undefined
    "noImplicitOverride": true,              // subclass overrides say `override`
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,
    "noPropertyAccessFromIndexSignature": true, // dynamic keys use obj["k"], declared keys use obj.k
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "allowUnreachableCode": false,           // error, not editor hint
    "allowUnusedLabels": false,
    "verbatimModuleSyntax": true,            // implies isolatedModules; type-only imports say `type`
    "isolatedModules": true,                 // Vite requires it
    "erasableSyntaxOnly": true,              // no enum, namespace, parameter properties, <T>x
    "noUncheckedSideEffectImports": true,
    "forceConsistentCasingInFileNames": true,
    "moduleDetection": "force",
    "skipLibCheck": true
  }
}
```

All of these were checked with `tsc` 7.0.2. `noUnusedLocals`/`noUnusedParameters` overlap Biome's recommended `noUnusedVariables`/`noUnusedFunctionParameters`/`noUnusedImports`. Keeping both is harmless; dropping the tsconfig pair keeps `tsc` focused on types. Not recommended: `isolatedDeclarations` (it is for publishing `.d.ts` files, and talkr publishes none).

## Recommended `biome.json` additions beyond `recommended`

```json
{
  "linter": {
    "rules": {
      "recommended": true,
      "suspicious": {
        "noExplicitAny": "error",
        "noEvolvingTypes": "error",
        "noTsIgnore": "error",
        "noUnnecessaryConditions": "error",
        "noImportCycles": "error",
        "noConsole": "error"
      },
      "style": {
        "noNonNullAssertion": "error",
        "noDefaultExport": "error",
        "noEnum": "error",
        "noNamespace": "error",
        "noParameterProperties": "error",
        "noParameterAssign": "error",
        "useImportType": "error",
        "useExportType": "error",
        "useThrowOnlyError": "error",
        "useConsistentTypeDefinitions": "error",
        "useReadonlyClassProperties": "error",
        "useNamingConvention": "error",
        "useFilenamingConvention": "error"
      },
      "correctness": { "noReactPropAssignments": "error" },
      "performance": { "noBarrelFile": "error", "noReExportAll": "error" },
      "nursery": {
        "noFloatingPromises": "error",
        "noMisusedPromises": "error",
        "useExhaustiveSwitchCases": "error",
        "useAwaitThenable": "error",
        "noUnsafeReturn": "error"
      }
    }
  },
  "overrides": [
    { "includes": ["*.config.ts"], "linter": { "rules": { "style": { "noDefaultExport": "off" } } } }
  ]
}
```

Notes:
- Several recommended rules default to *warning* or *information*. Run `biome ci --error-on-warnings` in CI ("Exits with an error status if any warning diagnostics are emitted", <https://biomejs.dev/reference/cli/#--error-on-warnings>). This is the counterpart of Rust's `-D warnings` in CI.
- `noConsole` is the TS counterpart of **No speech in logs**: Transcript text must not reach devtools logs. Allow a single logging module through an override if one is ever needed.
- `noUnnecessaryConditions` and every rule under `nursery` turn on the types domain (project scan plus inference), which has "a performance impact on the linting process".
- `noImportCycles` (suspicious, v2.x) was not exercised in the verification project **[unverified behaviour]**.
- Pin `@biomejs/biome` to an exact version, because nursery rules "can change at any time".

## Where Biome lacks a typescript-eslint equivalent

Checked against Biome's rule-sources table (<https://biomejs.dev/linter/rules/#typescript-eslint>) and typescript-eslint's `strict-type-checked` config source. No Biome rule exists for:
- `no-unsafe-assignment`, `no-unsafe-member-access`, `no-unsafe-call`, `no-unsafe-argument`
- `use-unknown-in-catch-callback-variable`
- `restrict-template-expressions`
- `return-await`
- `no-confusing-void-expression`
- `no-unnecessary-type-parameters`
- `no-unsafe-enum-comparison` (moot with no enums)
- `prefer-readonly-parameter-types`
- `consistent-type-assertions` (banning `as`)
- the React Compiler checks `set-state-in-effect`, `refs` and `purity`

Rules that exist but are nursery, so experimental:
- `noFloatingPromises`
- `noMisusedPromises`. It missed async JSX handlers in testing.
- `useExhaustiveSwitchCases`
- `useAwaitThenable`
- `noUnsafeReturn`
- `useStrictBooleanExpressions`
- `noUselessTypeAssertion`

## Candidate judgement-call rules for `CODING_STANDARDS.md`

1. **Narrow at the boundary.** A value of unknown shape (`invoke` rejection, `JSON.parse`, storage, `catch`) is typed `unknown` and narrowed once, where it enters, with a type guard. `any` from a dependency is wrapped the same way. Biome cannot see leaked `any` (no `no-unsafe-*`). Sources: Google #any-type; *Effective TS* Items 43, 46.
2. **Assertions explain themselves.** Every `as T` or `!` that survives lint carries a "because…" comment. Unsafe casts live inside one small, well-typed function, never at call sites. Prefer an annotation or `satisfies`. Sources: Google #type-and-non-nullability-assertions; *Effective TS* Items 9, 45.
3. **Unions model state.** Lifecycle state is a discriminated union on `kind`, matched exhaustively with an `assertNever` default. No boolean flags whose valid combinations live in someone's head. Sources: Handbook narrowing; *Effective TS* Items 29, 34, 59.
4. **Generated types are the contract.** IPC payload and error types come only from the Rust-generated file. Never hand-write, widen or `as`-cast them, and never edit the generated file. Sources: *Effective TS* Items 42, 74; Tauri calling-rust.
5. **Expected failures are data.** The UI branches on the generated IPC error union. `throw` is for bugs and unexpected failures, always an `Error` (with `cause` when wrapping). Prefer `try`/`await` over `.catch(cb)`, because only `catch` gets `unknown`. Sources: Google #exception-handling; tsconfig `useUnknownInCatchVariables`.
6. **No fire-and-forget in handlers.** Async work started from an event handler goes through a named function that handles its own rejection, called as `void start()`. No inline async arrows in JSX props: Biome's `noMisusedPromises` misses them. Sources: typescript-eslint `no-floating-promises`, `no-misused-promises`.
7. **Derive, don't sync.** Values computable from props or state are computed during render (with `useMemo` if expensive), not copied into state by an Effect. Effects exist only to synchronise with something outside React (Tauri events, the Overlay window) and clean up after themselves. Resetting state uses `key`. Source: react.dev "You Might Not Need an Effect".
8. **Immutable by default.** Props, IPC types and shared state use `readonly` fields and `readonly T[]`. Updates copy (`{ ...s }`, `toSorted`). Mutation is confined to locals that never escape. Sources: React purity rules; Google #use-readonly; *Effective TS* Item 14.
9. **Absence at the perimeter.** Use `undefined` for "not there" (it's what optional fields produce), and `null` only where an API dictates it. Don't put `| undefined` into a type alias; resolve absence where it arises. Sources: Google #nullableundefined-type-aliases; *Effective TS* Items 32, 33.
10. **Domain names in TS too.** Types, components and files use `GLOSSARY.md` terms, never their *Avoid* synonyms. Sources: *Effective TS* Item 41; mirrors the Rust standards.

## Follow-ups outside this note

- `GLOSSARY.md` has no entries for Biome, typescript-eslint, tsconfig, nursery or the IPC type generator. Per `AGENTS.md`, add them before these terms appear in `CODING_STANDARDS.md` or an ADR.
- The Rust↔TS type generator is not chosen yet (no mention in `docs/adr/`). Rules 4 and 9 depend on how it emits `Option<T>` and enums.
- A Biome/tsconfig ADR (the counterpart of ADR 0004) would hold the two config blocks above.
