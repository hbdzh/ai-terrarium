<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import {
  X,
  RefreshCw,
  Coins,
  Cpu,
  Users,
  Pencil,
  RotateCcw,
  Check,
  AlertTriangle,
  Globe2,
} from "lucide-vue-next";
import AdaptiveModal from "./ui/AdaptiveModal.vue";
import type {
  ExperimentDetail,
  ExperimentUsageBucket,
  ModelPriceEntry,
  PricingCatalog,
} from "../types";
import {
  aggregateExperimentUsage,
  aggregateUsageFromBuckets,
  findModelPrice,
  formatMoney,
  formatUnitPrice,
  type DisplayCurrency,
} from "../utils/pricing";
import { triggerHaptic } from "../utils/native";

const props = defineProps<{
  open: boolean;
  experiment: ExperimentDetail | null;
  catalog: PricingCatalog | null;
  loadingPricing?: boolean;
}>();

const emit = defineEmits<{
  close: [];
  refreshPricing: [];
  saveCustomPrice: [entry: ModelPriceEntry];
  deleteCustomPrice: [modelId: string];
}>();

const displayCurrency = ref<DisplayCurrency>("CNY");
const editingModel = ref<string | null>(null);
const editCurrency = ref<DisplayCurrency>("CNY");
const editInputPrice = ref("0");
const editOutputPrice = ref("0");
const showSourcesDetail = ref(false);
const remoteBuckets = ref<ExperimentUsageBucket[] | null>(null);

async function syncUsageBuckets() {
  const exp = props.experiment;
  if (!props.open || !exp) {
    remoteBuckets.value = null;
    return;
  }
  const totalCount = exp.totalMessageCount ?? exp.messages.length;
  if (totalCount <= exp.messages.length) {
    remoteBuckets.value = null;
    return;
  }
  try {
    const buckets = await invoke<ExperimentUsageBucket[]>("get_experiment_usage_buckets", {
      experimentId: exp.id,
    });
    if (props.open && props.experiment?.id === exp.id) {
      remoteBuckets.value = buckets;
    }
  } catch {
    // Fallback to loaded messages if query fails
  }
}

watch(
  () => [props.open, props.experiment?.id, props.experiment?.messages.length] as const,
  ([isOpen]) => {
    if (!isOpen) {
      editingModel.value = null;
      remoteBuckets.value = null;
      return;
    }
    void syncUsageBuckets();
  }
);

const usage = computed(() =>
  remoteBuckets.value !== null
    ? aggregateUsageFromBuckets(
        remoteBuckets.value,
        props.experiment?.config ?? null,
        props.catalog,
        displayCurrency.value
      )
    : aggregateExperimentUsage(
        props.experiment?.messages ?? [],
        props.experiment?.config ?? null,
        props.catalog,
        displayCurrency.value
      )
);

const configuredPreviewModels = computed(() => {
  const usedSet = new Set(usage.value.byModel.map((m) => m.modelName.toLowerCase()));
  const seen = new Set<string>();
  const extras: { modelName: string; agentLabels: string[]; price: ModelPriceEntry | null }[] = [];
  for (const ag of props.experiment?.config.agents ?? []) {
    const m = ag.modelName?.trim();
    if (!m) continue;
    const lower = m.toLowerCase();
    if (usedSet.has(lower)) continue;
    if (!seen.has(lower)) {
      seen.add(lower);
      extras.push({
        modelName: m,
        agentLabels: [ag.label],
        price: findModelPrice(m, props.catalog),
      });
    } else {
      const found = extras.find((e) => e.modelName.toLowerCase() === lower);
      if (found && !found.agentLabels.includes(ag.label)) {
        found.agentLabels.push(ag.label);
      }
    }
  }
  return extras;
});

const modelRows = computed(() => {
  const rows = usage.value.byModel.map((m) => ({
    ...m,
    consumed: true,
    agentLabels: [] as string[],
  }));
  for (const extra of configuredPreviewModels.value) {
    rows.push({
      modelName: extra.modelName,
      calls: 0,
      promptTokens: 0,
      completionTokens: 0,
      totalTokens: 0,
      price: extra.price,
      cost: null,
      consumed: false,
      agentLabels: extra.agentLabels,
    });
  }
  return rows;
});
const tokenBudget = computed(() => props.experiment?.config.tokenBudget ?? 0);
const budgetPct = computed(() => {
  if (tokenBudget.value <= 0) return 0;
  return Math.min(
    100,
    Math.round(((props.experiment?.totalTokens ?? usage.value.totalTokens) / tokenBudget.value) * 100)
  );
});

const avgCostPerTurn = computed(() => {
  const turns = Math.max(1, props.experiment?.totalTurns ?? usage.value.totalCalls);
  if (usage.value.totalCalls === 0) return 0;
  return usage.value.knownCost / turns;
});

const formattedUpdatedAt = computed(() => {
  const raw = props.catalog?.updatedAt;
  if (!raw) return "尚未拉取官网实时价格（当前使用内置参考价）";
  const d = new Date(raw);
  if (Number.isNaN(d.getTime())) return raw;
  return `官网价格更新于 ${d.toLocaleString("zh-CN", {
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  })}`;
});

const okSourceCount = computed(
  () => (props.catalog?.sources ?? []).filter((s) => s.ok).length
);

const totalSourceCount = computed(
  () => (props.catalog?.sources ?? []).length
);

function formatCompactTokens(n: number): string {
  return n.toLocaleString();
}

function isCustomOverride(modelName: string): boolean {
  const lower = modelName.trim().toLowerCase();
  return (props.catalog?.customOverrides ?? []).some(
    (e) => e.modelId.toLowerCase() === lower
  );
}

function startEditPrice(modelName: string, current: ModelPriceEntry | null) {
  editingModel.value = modelName;
  if (current) {
    editCurrency.value = current.currency.toUpperCase() === "USD" ? "USD" : "CNY";
    editInputPrice.value = String(current.inputPerMillion);
    editOutputPrice.value = String(current.outputPerMillion);
  } else {
    editCurrency.value = displayCurrency.value;
    editInputPrice.value = "0";
    editOutputPrice.value = "0";
  }
}

function cancelEditPrice() {
  editingModel.value = null;
}

function submitEditPrice(modelName: string) {
  const inp = Math.max(0, Number.parseFloat(editInputPrice.value) || 0);
  const outp = Math.max(0, Number.parseFloat(editOutputPrice.value) || 0);
  emit("saveCustomPrice", {
    modelId: modelName.trim().toLowerCase(),
    provider: "custom",
    currency: editCurrency.value,
    inputPerMillion: inp,
    outputPerMillion: outp,
    sourceLabel: "自定义",
    sourceUrl: null,
  });
  editingModel.value = null;
}

function resetCustomPrice(modelName: string) {
  emit("deleteCustomPrice", modelName.trim().toLowerCase());
  if (editingModel.value === modelName) {
    editingModel.value = null;
  }
}

function sourceBadgeClass(price: ModelPriceEntry | null): string {
  if (!price) return "bg-amber-50 text-amber-700 border-amber-200/80";
  if (price.sourceLabel === "自定义") {
    return "bg-violet-50 text-violet-700 border-violet-200/80";
  }
  if (price.sourceLabel.includes("官网") || price.sourceLabel.includes("实时")) {
    return "bg-emerald-50 text-emerald-700 border-emerald-200/80";
  }
  return "bg-slate-100 text-slate-600 border-slate-200/80";
}
</script>

<template>
  <AdaptiveModal
    :open="open"
    title="Token 消耗与费用统计"
    description="查看本局各模型及角色的 Token 消耗详情与实时官网价格估算费用"
    max-width-class="max-w-3xl"
    mobile-presentation="sheet"
    @close="emit('close')"
  >
    <template #header>
      <div class="shrink-0 flex items-center justify-between gap-3 px-5 py-4 border-b border-black/[0.06] bg-white">
        <div class="flex items-center gap-2.5 min-w-0">
          <div class="w-8 h-8 rounded-xl bg-[#007AFF]/10 text-[#007AFF] flex items-center justify-center shrink-0">
            <Coins class="w-4 h-4" />
          </div>
          <div class="min-w-0">
            <h2 class="text-[15px] font-semibold text-[#1D1D1F] truncate">
              Token 消耗与费用统计
            </h2>
            <p class="text-[11.5px] text-slate-500 truncate">
              {{ experiment?.title ?? "当前实验" }} · 共 {{ experiment?.totalTurns ?? 0 }} 轮发言
            </p>
          </div>
        </div>

        <div class="flex items-center gap-2 shrink-0">
          <!-- Currency Toggle -->
          <div class="inline-flex items-center p-0.5 rounded-lg bg-slate-100 border border-black/[0.06] text-[11.5px] font-medium">
            <button
              type="button"
              @click="triggerHaptic('light'); displayCurrency = 'CNY'"
              class="px-2 py-1 rounded-md transition-colors"
              :class="displayCurrency === 'CNY' ? 'bg-white text-[#1D1D1F] shadow-xs' : 'text-slate-500 hover:text-[#1D1D1F]'"
            >
              ¥ CNY
            </button>
            <button
              type="button"
              @click="triggerHaptic('light'); displayCurrency = 'USD'"
              class="px-2 py-1 rounded-md transition-colors"
              :class="displayCurrency === 'USD' ? 'bg-white text-[#1D1D1F] shadow-xs' : 'text-slate-500 hover:text-[#1D1D1F]'"
            >
              $ USD
            </button>
          </div>

          <!-- Refresh Official Prices -->
          <button
            type="button"
            :disabled="loadingPricing"
            @click="triggerHaptic('light'); emit('refreshPricing')"
            class="flex items-center gap-1.5 h-8 px-2.5 rounded-lg border border-black/[0.08] bg-white hover:bg-slate-50 active:scale-[0.98] text-[12px] font-medium text-slate-700 transition disabled:opacity-60"
            title="从 DeepSeek / 阿里云百炼 / 智谱 / OpenRouter 官网实时拉取最新模型单价"
          >
            <RefreshCw class="w-3.5 h-3.5 text-[#007AFF]" :class="{ 'animate-spin': loadingPricing }" />
            <span class="hidden sm:inline">{{ loadingPricing ? "同步中..." : "刷新官网价格" }}</span>
          </button>

          <button
            type="button"
            @click="emit('close')"
            class="w-8 h-8 rounded-lg flex items-center justify-center text-slate-400 hover:text-slate-700 hover:bg-black/[0.05] transition"
            aria-label="关闭"
          >
            <X class="w-4 h-4" />
          </button>
        </div>
      </div>
    </template>

    <div class="flex-1 min-h-0 overflow-y-auto px-5 py-4 space-y-5 bg-[#FAFAFC]">
      <!-- KPI Summary Cards -->
      <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
        <div class="rounded-2xl bg-white border border-black/[0.06] p-3.5 shadow-[0_1px_4px_rgba(0,0,0,0.02)]">
          <div class="text-[11.5px] text-slate-500 mb-1">累计估算费用</div>
          <div class="text-xl font-semibold text-[#1D1D1F] tabular-nums tracking-tight">
            {{ formatMoney(usage.knownCost, displayCurrency) }}
          </div>
          <div class="mt-1 text-[11px] text-slate-400">
            <span v-if="usage.unpricedModelCount > 0" class="text-amber-600">
              另有 {{ usage.unpricedModelCount }} 个模型暂未匹配单价
            </span>
            <span v-else>
              汇率 1 USD ≈ ¥{{ (catalog?.usdToCny ?? 7.25).toFixed(2) }}
            </span>
          </div>
        </div>

        <div class="rounded-2xl bg-white border border-black/[0.06] p-3.5 shadow-[0_1px_4px_rgba(0,0,0,0.02)]">
          <div class="text-[11.5px] text-slate-500 mb-1">Token 总消耗</div>
          <div class="text-xl font-semibold text-[#1D1D1F] tabular-nums tracking-tight">
            {{ formatCompactTokens(usage.totalTokens || experiment?.totalTokens || 0) }}
          </div>
          <div class="mt-1 flex items-center gap-2 text-[11px] text-slate-500 tabular-nums">
            <span>输入 {{ formatCompactTokens(usage.totalPromptTokens) }}</span>
            <span class="text-slate-300">·</span>
            <span>输出 {{ formatCompactTokens(usage.totalCompletionTokens) }}</span>
          </div>
        </div>

        <div class="rounded-2xl bg-white border border-black/[0.06] p-3.5 shadow-[0_1px_4px_rgba(0,0,0,0.02)]">
          <div class="text-[11.5px] text-slate-500 mb-1">
            {{ tokenBudget > 0 ? "Token 预算进度" : "单轮平均费用" }}
          </div>
          <div class="text-xl font-semibold text-[#1D1D1F] tabular-nums tracking-tight">
            {{
              tokenBudget > 0
                ? `${budgetPct}%`
                : formatMoney(avgCostPerTurn, displayCurrency)
            }}
          </div>
          <div class="mt-1 text-[11px] text-slate-400 tabular-nums">
            <template v-if="tokenBudget > 0">
              上限 {{ formatCompactTokens(tokenBudget) }} · 均价 {{ formatMoney(avgCostPerTurn, displayCurrency) }}/轮
            </template>
            <template v-else>
              共统计 {{ usage.totalCalls }} 次模型调用
            </template>
          </div>
        </div>
      </div>

      <!-- Empty State -->
      <div
        v-if="usage.byModel.length === 0"
        class="rounded-2xl bg-white border border-black/[0.06] p-6 text-center space-y-2"
      >
        <p class="text-[13px] font-medium text-slate-700">当前实验尚无发言消耗记录</p>
        <p class="text-[12px] text-slate-400">
          点击「开始」或「下一轮」产生对话后，这里会自动按各角色所用模型分别统计输入/输出 Token 与费用。
        </p>
      </div>

      <!-- By Model Breakdown -->
      <section class="space-y-2.5">
        <div class="flex items-center justify-between">
          <h3 class="flex items-center gap-1.5 text-[12.5px] font-semibold text-[#1D1D1F]">
            <Cpu class="w-3.5 h-3.5 text-[#007AFF]" />
            <span>{{ usage.byModel.length > 0 ? "按模型消耗与计价明细" : "当前配置模型参考单价" }}</span>
          </h3>
          <span class="text-[11px] text-slate-400">点击铅笔可自定义单价</span>
        </div>

        <div class="space-y-2">
          <div
            v-for="item in modelRows"
            :key="item.modelName"
            class="rounded-2xl p-3.5 space-y-2.5"
            :class="
              item.consumed
                ? 'bg-white border border-black/[0.06] shadow-[0_1px_3px_rgba(0,0,0,0.02)]'
                : 'bg-white/75 border border-dashed border-black/[0.09]'
            "
          >
            <div class="flex flex-wrap items-start justify-between gap-2">
              <div class="min-w-0 space-y-1">
                <div class="flex flex-wrap items-center gap-2">
                  <span class="font-mono text-[13px] font-semibold text-[#1D1D1F] break-all">
                    {{ item.modelName }}
                  </span>
                  <span
                    class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full border text-[10.5px] font-medium"
                    :class="sourceBadgeClass(item.price)"
                  >
                    <AlertTriangle v-if="!item.price" class="w-3 h-3" />
                    <span>{{ item.price ? item.price.sourceLabel : "未匹配官网单价" }}</span>
                  </span>
                  <span v-if="item.consumed" class="text-[11px] text-slate-400 tabular-nums">
                    {{ item.calls }} 次调用
                  </span>
                  <span v-else class="text-[11px] text-slate-400">
                    {{ item.agentLabels.join("、") }} · 尚未发言
                  </span>
                </div>

                <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[11.5px] text-slate-500 tabular-nums">
                  <template v-if="item.consumed">
                    <span>输入 {{ formatCompactTokens(item.promptTokens) }}</span>
                    <span>输出 {{ formatCompactTokens(item.completionTokens) }}</span>
                    <span class="font-medium text-slate-600">合计 {{ formatCompactTokens(item.totalTokens) }} tok</span>
                  </template>
                  <span v-if="item.price" class="text-slate-400">
                    单价: {{ formatUnitPrice(item.price) }}
                  </span>
                  <span v-else-if="!item.consumed" class="text-slate-400">
                    暂无价格记录，点击右侧铅笔可手动填写
                  </span>
                </div>
              </div>

              <div class="flex items-center gap-1.5 shrink-0">
                <div v-if="item.consumed" class="text-right mr-0.5">
                  <div class="text-[14px] font-semibold text-[#1D1D1F] tabular-nums">
                    {{ item.cost !== null ? formatMoney(item.cost, displayCurrency) : "—" }}
                  </div>
                </div>

                <button
                  type="button"
                  @click="startEditPrice(item.modelName, item.price)"
                  class="w-7 h-7 rounded-lg flex items-center justify-center text-slate-400 hover:text-[#007AFF] hover:bg-[#007AFF]/10 transition"
                  title="自定义此模型单价"
                >
                  <Pencil class="w-3.5 h-3.5" />
                </button>
                <button
                  v-if="isCustomOverride(item.modelName)"
                  type="button"
                  @click="resetCustomPrice(item.modelName)"
                  class="w-7 h-7 rounded-lg flex items-center justify-center text-slate-400 hover:text-amber-600 hover:bg-amber-50 transition"
                  title="恢复官网同步价格"
                >
                  <RotateCcw class="w-3.5 h-3.5" />
                </button>
              </div>
            </div>

            <!-- Inline Price Editor -->
            <div
              v-if="editingModel === item.modelName"
              class="pt-2.5 border-t border-black/[0.06] flex flex-wrap items-end gap-2.5"
            >
              <label class="space-y-1 text-[11px] text-slate-500">
                <span class="block">币种</span>
                <select
                  v-model="editCurrency"
                  class="h-8 px-2 rounded-lg bg-slate-50 border border-black/[0.1] text-[12px] text-[#1D1D1F] outline-none"
                >
                  <option value="CNY">人民币 (¥)</option>
                  <option value="USD">美元 ($)</option>
                </select>
              </label>
              <label class="space-y-1 text-[11px] text-slate-500 flex-1 min-w-[110px]">
                <span class="block">输入单价 / 百万 Token</span>
                <input
                  v-model="editInputPrice"
                  type="number"
                  step="0.0001"
                  min="0"
                  class="w-full h-8 px-2.5 rounded-lg bg-slate-50 border border-black/[0.1] text-[12px] text-[#1D1D1F] tabular-nums outline-none focus:ring-2 focus:ring-[#007AFF]/25"
                />
              </label>
              <label class="space-y-1 text-[11px] text-slate-500 flex-1 min-w-[110px]">
                <span class="block">输出单价 / 百万 Token</span>
                <input
                  v-model="editOutputPrice"
                  type="number"
                  step="0.0001"
                  min="0"
                  class="w-full h-8 px-2.5 rounded-lg bg-slate-50 border border-black/[0.1] text-[12px] text-[#1D1D1F] tabular-nums outline-none focus:ring-2 focus:ring-[#007AFF]/25"
                />
              </label>
              <div class="flex items-center gap-1.5">
                <button
                  type="button"
                  @click="submitEditPrice(item.modelName)"
                  class="h-8 px-3 rounded-lg bg-[#007AFF] hover:bg-[#0066D6] text-white text-[12px] font-medium flex items-center gap-1 transition"
                >
                  <Check class="w-3.5 h-3.5" />
                  <span>保存</span>
                </button>
                <button
                  type="button"
                  @click="cancelEditPrice"
                  class="h-8 px-2.5 rounded-lg bg-slate-100 hover:bg-slate-200 text-slate-600 text-[12px] transition"
                >
                  取消
                </button>
              </div>
            </div>
          </div>
        </div>
      </section>

      <!-- By Agent Breakdown -->
      <section v-if="usage.byAgent.length > 0" class="space-y-2.5">
        <h3 class="flex items-center gap-1.5 text-[12.5px] font-semibold text-[#1D1D1F]">
          <Users class="w-3.5 h-3.5 text-[#007AFF]" />
          <span>按角色消耗分摊</span>
        </h3>

        <div class="rounded-2xl bg-white border border-black/[0.06] divide-y divide-black/[0.05] overflow-hidden">
          <div
            v-for="ag in usage.byAgent"
            :key="ag.agentKey"
            class="px-4 py-3 space-y-1.5"
          >
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-2 min-w-0">
                <span class="text-[13px] font-medium text-[#1D1D1F] truncate">{{ ag.agentLabel }}</span>
                <span class="font-mono text-[11px] text-slate-400 truncate">{{ ag.modelName }}</span>
                <span class="text-[11px] text-slate-400 shrink-0">{{ ag.calls }} 轮</span>
              </div>
              <div class="text-right shrink-0 tabular-nums">
                <span class="text-[13px] font-semibold text-[#1D1D1F]">
                  {{ ag.cost !== null ? formatMoney(ag.cost, displayCurrency) : "—" }}
                </span>
                <span class="ml-2 text-[11.5px] text-slate-500">
                  {{ formatCompactTokens(ag.totalTokens) }} tok
                </span>
              </div>
            </div>
            <div class="h-1.5 w-full rounded-full bg-slate-100 overflow-hidden">
              <div
                class="h-full rounded-full bg-[#007AFF]/75 transition-[width] duration-300"
                :style="{
                  width: `${
                    usage.totalTokens > 0
                      ? Math.max(2, Math.round((ag.totalTokens / usage.totalTokens) * 100))
                      : 0
                  }%`,
                }"
              ></div>
            </div>
            <div class="flex items-center justify-between text-[11px] text-slate-400 tabular-nums">
              <span>输入 {{ formatCompactTokens(ag.promptTokens) }} · 输出 {{ formatCompactTokens(ag.completionTokens) }}</span>
              <span>
                占比 {{
                  usage.totalTokens > 0
                    ? Math.round((ag.totalTokens / usage.totalTokens) * 100)
                    : 0
                }}%
              </span>
            </div>
          </div>
        </div>
      </section>
    </div>

    <template #footer>
      <div class="shrink-0 px-5 py-3 border-t border-black/[0.06] bg-white space-y-2">
        <div class="flex flex-wrap items-center justify-between gap-2 text-[11.5px] text-slate-500">
          <div class="flex items-center gap-1.5 min-w-0">
            <Globe2 class="w-3.5 h-3.5 text-slate-400 shrink-0" />
            <span class="truncate">{{ formattedUpdatedAt }}</span>
          </div>
          <button
            v-if="totalSourceCount > 0"
            type="button"
            @click="showSourcesDetail = !showSourcesDetail"
            class="text-[#007AFF] hover:underline shrink-0 text-[11.5px]"
          >
            数据源状态 ({{ okSourceCount }}/{{ totalSourceCount }})
          </button>
        </div>

        <div
          v-if="showSourcesDetail && catalog?.sources.length"
          class="flex flex-wrap gap-1.5 pt-1"
        >
          <span
            v-for="src in catalog.sources"
            :key="src.id"
            :title="src.error ? `${src.url}\n错误: ${src.error}` : `${src.url}\n已解析 ${src.count} 条`"
            class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full border text-[10.5px]"
            :class="
              src.ok
                ? 'bg-emerald-50 text-emerald-700 border-emerald-200/80'
                : 'bg-rose-50 text-rose-600 border-rose-200/80'
            "
          >
            <span class="w-1.5 h-1.5 rounded-full" :class="src.ok ? 'bg-emerald-500' : 'bg-rose-500'"></span>
            <span>{{ src.name }}</span>
            <span v-if="src.ok" class="opacity-75">({{ src.count }})</span>
          </span>
        </div>
      </div>
    </template>
  </AdaptiveModal>
</template>
