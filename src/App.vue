<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { EverythingStatus, HonorCategory, HonorItem, HonorReport } from "./types";

const bgmUrl = new URL("../assests/Herbert von Karajan - 拉德斯基进行曲.ogg", import.meta.url).href;

type ViewState = "checking" | "missing" | "ready" | "scanning" | "done" | "error";

const state = ref<ViewState>("checking");
const statusMessage = ref("");
const errorMessage = ref("");
const report = ref<HonorReport | null>(null);
const muted = ref(false);
const bgmAudio = ref<HTMLAudioElement | null>(null);
const exportingDebug = ref(false);
const debugExportPath = ref("");
const scanProgress = ref(0);
const scanProgressText = ref("正在等待颁奖典礼开幕");
const progressTimer = ref<number | null>(null);

const categoryLabels: Record<HonorCategory, string> = {
  messaging: "通讯软件代表团",
  browser: "浏览器方阵",
  electron: "Electron 家族",
  developer: "开发环境天团",
  game: "游戏平台嘉宾",
  cache: "常见缓存后勤部",
  large: "巨型荣誉展示区",
};

const mainStats = computed(() => {
  const totals = report.value?.totals;
  if (!totals) {
    return [];
  }
  return [
    ["Electron", totals.electronApps, "位"],
    ["浏览器", totals.browsers, "位"],
    ["通讯软件", totals.messagingApps, "位"],
    ["开发环境", totals.developerTools, "套"],
    ["Node", totals.nodeVersions, "个版本"],
    ["Python", totals.pythonEnvironments, "个环境"],
  ];
});

const groupedItems = computed(() => {
  if (!report.value) {
    return [];
  }
  return (Object.keys(categoryLabels) as HonorCategory[])
    .map((category) => ({
      category,
      label: categoryLabels[category],
      items:
        category === "large"
          ? report.value?.topLargeItems ?? []
          : report.value?.categories[category] ?? [],
    }))
    .filter((group) => group.items.length > 0);
});

onMounted(() => {
  void checkEverything();
});

onBeforeUnmount(() => {
  stopMusic();
  stopProgress();
});

async function checkEverything() {
  state.value = "checking";
  errorMessage.value = "";
  try {
    const result = await invoke<EverythingStatus>("check_everything");
    if (result.available) {
      state.value = "ready";
      statusMessage.value = "Everything 已就位，Windows 荣誉委员会可以开会了。";
    } else {
      state.value = "missing";
      statusMessage.value =
        result.message ??
        "检测到您尚未启动 Everything。\n\n为了避免像传统扫描工具一样疯狂读取磁盘，\n本程序需要借助 Everything 的实时索引。\n\n请启动 Everything 后重新点击继续。";
    }
  } catch (error) {
    state.value = "missing";
    statusMessage.value = String(error);
  }
}

async function scanHonors() {
  state.value = "scanning";
  report.value = null;
  debugExportPath.value = "";
  startProgress();
  startMusic();
  try {
    await delay(1200);
    report.value = await invoke<HonorReport>("scan_honors");
    finishProgress();
    state.value = "done";
  } catch (error) {
    stopProgress();
    state.value = "error";
    errorMessage.value = String(error);
  }
}

function startProgress() {
  stopProgress();
  scanProgress.value = 8;
  scanProgressText.value = "正在请 Everything 宣读提名名单";
  progressTimer.value = window.setInterval(() => {
    if (scanProgress.value < 35) {
      scanProgress.value += 4;
      scanProgressText.value = "正在请 Everything 宣读提名名单";
    } else if (scanProgress.value < 75) {
      scanProgress.value += 3;
      scanProgressText.value = "正在整理 Windows 荣誉档案";
    } else if (scanProgress.value < 92) {
      scanProgress.value += 1;
      scanProgressText.value = "正在盖章、拉横幅、奏乐";
    }
  }, 180);
}

function finishProgress() {
  stopProgress();
  scanProgress.value = 100;
  scanProgressText.value = "荣誉名单已经盖章";
}

function stopProgress() {
  if (progressTimer.value !== null) {
    window.clearInterval(progressTimer.value);
    progressTimer.value = null;
  }
}

async function exportDebugReport() {
  exportingDebug.value = true;
  debugExportPath.value = "";
  try {
    debugExportPath.value = await invoke<string>("export_debug_report_file_command");
  } catch (error) {
    errorMessage.value = `调试报告导出失败：${String(error)}`;
    state.value = "error";
  } finally {
    exportingDebug.value = false;
  }
}

function delay(ms: number) {
  return new Promise((resolve) => window.setTimeout(resolve, ms));
}

function formatSize(bytes?: number | null) {
  if (!bytes) {
    return "荣誉值若干";
  }
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  return `${value.toFixed(value >= 10 ? 0 : 1)} ${units[unitIndex]}`;
}

function samplePath(item: HonorItem) {
  return item.pathsSample[0] ?? "Everything 荣誉索引";
}

function toggleMute() {
  muted.value = !muted.value;
  if (muted.value) {
    stopMusic();
  } else if (state.value === "scanning" || state.value === "done") {
    startMusic();
  }
}

function startMusic() {
  if (muted.value) {
    return;
  }
  const audio = bgmAudio.value;
  if (!audio) {
    return;
  }
  audio.volume = 0.42;
  audio.loop = true;
  void audio.play().catch(() => undefined);
}

function stopMusic() {
  const audio = bgmAudio.value;
  if (audio) {
    audio.pause();
  }
}
</script>

<template>
  <main class="app-shell" :class="`state-${state}`">
    <audio ref="bgmAudio" :src="bgmUrl" preload="auto" loop></audio>
    <div class="sky sky-a">喜报</div>
    <div class="sky sky-b">年度表彰</div>
    <button class="sound-toggle" type="button" @click="toggleMute">
      {{ muted ? "开锣鼓" : "静音" }}
    </button>

    <section class="hero">
      <p class="committee">Windows 荣誉委员会 · 2026 年度表彰大会</p>
      <h1>喜 报</h1>
      <p class="subtitle">
        经过 Windows 荣誉委员会严格审核，<br />
        您成功获得：<strong>《2026 Windows 杰出贡献奖》</strong>
      </p>
    </section>

    <section v-if="state === 'checking'" class="stage">
      <div class="seal">审</div>
      <h2>正在请 Everything 入席...</h2>
    </section>

    <section v-else-if="state === 'missing'" class="stage missing">
      <div class="seal">等</div>
      <h2>检测到您尚未启动 Everything。</h2>
      <p class="preline">{{ statusMessage }}</p>
      <button class="primary-button" type="button" @click="checkEverything">重新检测</button>
    </section>

    <section v-else-if="state === 'ready'" class="stage">
      <div class="seal">奖</div>
      <h2>{{ statusMessage }}</h2>
      <p>本程序只读取 Everything 的实时索引信息，只报喜，不报忧。</p>
      <button class="primary-button" type="button" @click="scanHonors">开始颁奖</button>
    </section>

    <section v-else-if="state === 'scanning'" class="stage scanning">
      <div class="progress-medal">荣誉统计中</div>
      <h2>正在统计您的 Windows 荣誉...</h2>
      <p>{{ scanProgressText }}</p>
      <div class="progress-wrap" role="progressbar" :aria-valuenow="scanProgress" aria-valuemin="0" aria-valuemax="100">
        <div class="progress-bar" :style="{ width: `${scanProgress}%` }"></div>
      </div>
      <div class="progress-number">{{ scanProgress }}%</div>
      <div class="ribbon-lines" aria-hidden="true">
        <span v-for="n in 10" :key="n"></span>
      </div>
    </section>

    <section v-else-if="state === 'error'" class="stage missing">
      <div class="seal">候</div>
      <h2>颁奖典礼暂缓入场</h2>
      <p class="preline">{{ errorMessage }}</p>
      <button class="primary-button" type="button" @click="checkEverything">重新检测</button>
    </section>

    <section v-else-if="report" class="results">
      <div class="award-banner">
        <span>年度最终大奖</span>
        <strong>{{ report.finalAward }}</strong>
      </div>

      <div class="debug-actions">
        <button class="secondary-button" type="button" :disabled="exportingDebug" @click="exportDebugReport">
          {{ exportingDebug ? "正在整理调试 JSON..." : "导出调试 JSON" }}
        </button>
        <p v-if="debugExportPath">已导出到：{{ debugExportPath }}</p>
        <p v-else>导出的 JSON 只包含 Everything 索引元数据和分类结果，方便把未确认的大文件候选加入后续正式规则。</p>
      </div>

      <div class="stats-grid">
        <article v-for="[label, value, unit] in mainStats" :key="label" class="stat-card">
          <span>{{ label }}</span>
          <strong>{{ value }}</strong>
          <em>{{ unit }}</em>
        </article>
      </div>

      <article v-if="report.easterEgg" class="easter-egg">
        <h2>隐藏颁奖词</h2>
        <p>{{ report.easterEgg }}</p>
      </article>

      <section v-if="report.spotlightMetrics.length" class="spotlight-section">
        <div class="section-title">
          <span>荣誉加冕指标</span>
          <strong>Everything 跨盘索引特别呈现</strong>
        </div>
        <div class="spotlight-grid">
          <article v-for="metric in report.spotlightMetrics" :key="metric.id" class="spotlight-card">
            <span>{{ metric.title }}</span>
            <strong>{{ metric.value }}</strong>
            <em>{{ metric.subtitle }}</em>
            <p>{{ metric.joke }}</p>
          </article>
        </div>
      </section>

      <div class="category-grid">
        <article v-for="group in groupedItems" :key="group.category" class="category-section">
          <h2>{{ group.label }}</h2>
          <ul>
            <li v-for="item in group.items" :key="item.id">
              <div>
                <strong>{{ item.name }}</strong>
                <span>{{ item.count }} 项荣誉 · {{ formatSize(item.sizeBytes) }}</span>
                <small>{{ samplePath(item) }}</small>
              </div>
              <p>{{ item.jokes[0] }}</p>
            </li>
          </ul>
        </article>
      </div>
    </section>
  </main>
</template>
