import type {
  ExperimentConfig,
  ExperimentUsageBucket,
  ModelPriceEntry,
  PricingCatalog,
  TimelineMessage,
} from "../types";

export type DisplayCurrency = "CNY" | "USD";

const MODEL_ALIASES: Record<string, string> = {
  "deepseek-chat": "deepseek-flash",
  "deepseek-v4-flash": "deepseek-flash",
  "deepseek-v4-flash-vision-exp": "deepseek-flash",
  "deepseek-reasoner": "deepseek-v4-pro",
  "deepseek-r1": "deepseek-v4-pro",
};

function stripDateOrVariantSuffix(id: string): string {
  // e.g. qwen3.6-plus-2026-04-02 -> qwen3.6-plus
  return id
    .replace(/-\d{4}-\d{2}-\d{2}$/, "")
    .replace(/-\d{6}$/, "")
    .replace(/-(latest|preview)$/, "");
}

function lookupInList(
  rawLower: string,
  list: ModelPriceEntry[]
): ModelPriceEntry | null {
  if (!rawLower || list.length === 0) return null;

  const bare = rawLower.includes("/")
    ? rawLower.slice(rawLower.indexOf("/") + 1)
    : rawLower;
  const aliased = MODEL_ALIASES[bare] ?? MODEL_ALIASES[rawLower] ?? null;
  const stripped = stripDateOrVariantSuffix(bare);

  const candidates = [rawLower, bare];
  if (aliased) candidates.push(aliased);
  if (stripped !== bare) candidates.push(stripped);

  for (const cand of candidates) {
    const exact = list.find((e) => e.modelId.toLowerCase() === cand);
    if (exact) return exact;
  }

  // Fallback: match when catalog has `vendor/model` and user entered `model`
  for (const cand of candidates) {
    const suffixMatch = list.find((e) => {
      const eid = e.modelId.toLowerCase();
      return eid.endsWith(`/${cand}`) && !eid.includes(":");
    });
    if (suffixMatch) return suffixMatch;
  }

  // Prefix fallback (prefer longest matching base model name)
  let best: ModelPriceEntry | null = null;
  let bestLen = 0;
  for (const e of list) {
    const eid = e.modelId.toLowerCase();
    if (eid.includes(":")) continue;
    if (bare.startsWith(`${eid}-`) && eid.length > bestLen) {
      best = e;
      bestLen = eid.length;
    }
  }
  return best;
}

export function findModelPrice(
  modelName: string,
  catalog: PricingCatalog | null
): ModelPriceEntry | null {
  const lower = modelName.trim().toLowerCase();
  if (!lower || !catalog) return null;

  const customMatch = lookupInList(lower, catalog.customOverrides ?? []);
  if (customMatch) return customMatch;

  return lookupInList(lower, catalog.entries ?? []);
}

export function convertAmount(
  amount: number,
  fromCurrency: string,
  toCurrency: DisplayCurrency,
  usdToCny: number
): number {
  const rate = usdToCny > 0 ? usdToCny : 7.25;
  const fromUsd = fromCurrency.toUpperCase() === "USD";
  if (toCurrency === "USD") {
    return fromUsd ? amount : amount / rate;
  }
  return fromUsd ? amount * rate : amount;
}

export function calculateCostInCurrency(
  promptTokens: number,
  completionTokens: number,
  price: ModelPriceEntry,
  displayCurrency: DisplayCurrency,
  usdToCny: number
): number {
  const rawCost =
    (promptTokens * price.inputPerMillion +
      completionTokens * price.outputPerMillion) /
    1_000_000;
  return convertAmount(rawCost, price.currency, displayCurrency, usdToCny);
}

export function formatMoney(amount: number, currency: DisplayCurrency): string {
  const sym = currency === "USD" ? "$" : "¥";
  if (!Number.isFinite(amount) || amount <= 0) return `${sym}0.00`;
  if (amount < 0.0001) return `${sym}${amount.toFixed(6)}`;
  if (amount < 0.01) return `${sym}${amount.toFixed(4)}`;
  if (amount < 10) return `${sym}${amount.toFixed(4)}`;
  return `${sym}${amount.toFixed(2)}`;
}

export function formatUnitPrice(price: ModelPriceEntry): string {
  const sym = price.currency.toUpperCase() === "USD" ? "$" : "¥";
  const fmt = (n: number) => {
    if (n === 0) return "0";
    if (n < 0.01) return n.toFixed(4).replace(/0+$/, "").replace(/\.$/, "");
    if (n < 10) return n.toFixed(3).replace(/0+$/, "").replace(/\.$/, "");
    return n.toFixed(2).replace(/\.00$/, "");
  };
  return `${sym}${fmt(price.inputPerMillion)} / ${sym}${fmt(price.outputPerMillion)} 每百万`;
}

export interface ModelUsageSummary {
  modelName: string;
  calls: number;
  promptTokens: number;
  completionTokens: number;
  totalTokens: number;
  price: ModelPriceEntry | null;
  cost: number | null;
}

export interface AgentUsageSummary {
  agentKey: string;
  agentLabel: string;
  modelName: string;
  calls: number;
  promptTokens: number;
  completionTokens: number;
  totalTokens: number;
  cost: number | null;
}

export interface ExperimentUsageSummary {
  totalCalls: number;
  totalPromptTokens: number;
  totalCompletionTokens: number;
  totalTokens: number;
  knownCost: number;
  unpricedModelCount: number;
  byModel: ModelUsageSummary[];
  byAgent: AgentUsageSummary[];
}

export function aggregateUsageFromBuckets(
  buckets: ExperimentUsageBucket[],
  config: ExperimentConfig | null,
  catalog: PricingCatalog | null,
  displayCurrency: DisplayCurrency
): ExperimentUsageSummary {
  const usdToCny = catalog?.usdToCny && catalog.usdToCny > 0 ? catalog.usdToCny : 7.25;
  const agentLabels = new Map<string, string>();
  (config?.agents ?? []).forEach((a) => {
    agentLabels.set(a.id, a.label);
  });

  const modelMap = new Map<
    string,
    { calls: number; promptTokens: number; completionTokens: number; totalTokens: number }
  >();
  const agentMap = new Map<
    string,
    {
      agentKey: string;
      agentLabel: string;
      modelName: string;
      calls: number;
      promptTokens: number;
      completionTokens: number;
      totalTokens: number;
    }
  >();

  let totalCalls = 0;
  let totalPromptTokens = 0;
  let totalCompletionTokens = 0;
  let totalTokens = 0;

  for (const b of buckets) {
    const hasTokens = b.totalTokens > 0 || b.promptTokens > 0 || b.completionTokens > 0;
    const model = b.modelName?.trim() ?? "";
    if (!hasTokens && !model) continue;

    totalCalls += b.calls;
    totalPromptTokens += b.promptTokens;
    totalCompletionTokens += b.completionTokens;
    totalTokens += b.totalTokens;

    const modelKey = model || "未知模型";
    const mEntry = modelMap.get(modelKey) ?? {
      calls: 0,
      promptTokens: 0,
      completionTokens: 0,
      totalTokens: 0,
    };
    mEntry.calls += b.calls;
    mEntry.promptTokens += b.promptTokens;
    mEntry.completionTokens += b.completionTokens;
    mEntry.totalTokens += b.totalTokens;
    modelMap.set(modelKey, mEntry);

    const aid = b.agentId ?? "__system__";
    const label = b.agentId
      ? agentLabels.get(b.agentId) ?? b.agentId
      : "系统 / 旁白";
    const agentCompositeKey = `${aid}::${modelKey}`;
    const aEntry = agentMap.get(agentCompositeKey) ?? {
      agentKey: agentCompositeKey,
      agentLabel: label,
      modelName: modelKey,
      calls: 0,
      promptTokens: 0,
      completionTokens: 0,
      totalTokens: 0,
    };
    aEntry.calls += b.calls;
    aEntry.promptTokens += b.promptTokens;
    aEntry.completionTokens += b.completionTokens;
    aEntry.totalTokens += b.totalTokens;
    agentMap.set(agentCompositeKey, aEntry);
  }

  let knownCost = 0;
  let unpricedModelCount = 0;

  const byModel: ModelUsageSummary[] = Array.from(modelMap.entries())
    .map(([modelName, stats]) => {
      const price = findModelPrice(modelName, catalog);
      const cost = price
        ? calculateCostInCurrency(
            stats.promptTokens,
            stats.completionTokens,
            price,
            displayCurrency,
            usdToCny
          )
        : null;
      if (cost !== null) {
        knownCost += cost;
      } else {
        unpricedModelCount += 1;
      }
      return {
        modelName,
        ...stats,
        price,
        cost,
      };
    })
    .sort((a, b) => b.totalTokens - a.totalTokens);

  const byAgent: AgentUsageSummary[] = Array.from(agentMap.values())
    .map((entry) => {
      const price = findModelPrice(entry.modelName, catalog);
      const cost = price
        ? calculateCostInCurrency(
            entry.promptTokens,
            entry.completionTokens,
            price,
            displayCurrency,
            usdToCny
          )
        : null;
      return {
        ...entry,
        cost,
      };
    })
    .sort((a, b) => b.totalTokens - a.totalTokens);

  return {
    totalCalls,
    totalPromptTokens,
    totalCompletionTokens,
    totalTokens,
    knownCost,
    unpricedModelCount,
    byModel,
    byAgent,
  };
}

export function aggregateExperimentUsage(
  messages: TimelineMessage[],
  config: ExperimentConfig | null,
  catalog: PricingCatalog | null,
  displayCurrency: DisplayCurrency
): ExperimentUsageSummary {
  const buckets: ExperimentUsageBucket[] = messages.map((m) => ({
    modelName: m.modelName,
    agentId: m.agentId,
    calls: 1,
    promptTokens: m.promptTokens,
    completionTokens: m.completionTokens,
    totalTokens: m.totalTokens,
  }));
  return aggregateUsageFromBuckets(buckets, config, catalog, displayCurrency);
}
