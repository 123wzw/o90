<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { RefreshCw, Cpu, MemoryStick, HardDrive, Activity } from 'lucide-svelte';
  import ResourceChart from '@/components/ResourceChart.svelte';
  import LoadingSpinner from '@/components/LoadingSpinner.svelte';
  import { formatBytes, formatPercent } from '@/utils/format';
  import { getSystemStats, getProcessList, getDiskInfo, gracefulKillProcess } from '@/utils/tauri';
  import {
    systemStats,
    statsHistory,
    isLoading,
    withLoading,
    addStatsHistory
  } from '@/stores/appStore';
  import type { ProcessInfo, DiskInfo } from '@/types';

  let processes: ProcessInfo[] = [];
  let disks: DiskInfo[] = [];
  let refreshInterval: number;
  let cpuHistory: number[] = [];
  let memoryHistory: number[] = [];

  async function refreshData() {
    await withLoading(async () => {
      $systemStats = await getSystemStats();
      if ($systemStats) {
        addStatsHistory($systemStats);
        cpuHistory = [...cpuHistory, $systemStats.cpu_usage].slice(-30);
        const memPercent = ($systemStats.memory_used / $systemStats.memory_total) * 100;
        memoryHistory = [...memoryHistory, memPercent].slice(-30);
      }
      processes = await getProcessList();
      disks = await getDiskInfo();
    });
  }

  onMount(async () => {
    await refreshData();
    refreshInterval = window.setInterval(refreshData, 2000);
  });

  onDestroy(() => {
    if (refreshInterval) {
      clearInterval(refreshInterval);
    }
  });

  $: sortedProcesses = processes
    .slice()
    .sort((a, b) => b.cpu_usage - a.cpu_usage)
    .slice(0, 10);

  $: memoryPercent = $systemStats
    ? (($systemStats.memory_used / $systemStats.memory_total) * 100)
    : 0;
</script>

<div class="p-6 space-y-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-2xl font-bold text-white">资源监控</h1>
      <p class="text-dark-400 mt-1">实时系统资源使用情况</p>
    </div>
    <button class="btn-secondary btn-sm" on:click={refreshData} disabled={$isLoading}>
      {#if $isLoading}
        <LoadingSpinner size={16} />
      {:else}
        <RefreshCw class="w-4 h-4" />
      {/if}
      刷新
    </button>
  </div>

  {#if $systemStats}
    <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
      <div class="chart-container opacity-0 animate-fade-in">
        <div class="flex items-center gap-2 mb-4">
          <Cpu class="w-5 h-5 text-primary-500" />
          <h3 class="font-semibold text-white">CPU 使用率</h3>
          <span class="ml-auto text-2xl font-bold font-mono text-primary-500">
            {$systemStats.cpu_usage.toFixed(1)}%
          </span>
        </div>
        <ResourceChart data={cpuHistory} label="CPU" color="#3b82f6" />
      </div>

      <div class="chart-container opacity-0 animate-fade-in stagger-1">
        <div class="flex items-center gap-2 mb-4">
          <MemoryStick class="w-5 h-5 text-success-500" />
          <h3 class="font-semibold text-white">内存使用率</h3>
          <span class="ml-auto text-2xl font-bold font-mono text-success-500">
            {memoryPercent.toFixed(1)}%
          </span>
        </div>
        <ResourceChart data={memoryHistory} label="Memory" color="#10b981" />
        <div class="mt-4 grid grid-cols-3 gap-4 text-center">
          <div>
            <div class="text-xl font-bold text-white font-mono">
              {formatBytes($systemStats.memory_total)}
            </div>
            <div class="text-xs text-dark-500">总计</div>
          </div>
          <div>
            <div class="text-xl font-bold text-success-500 font-mono">
              {formatBytes($systemStats.memory_used)}
            </div>
            <div class="text-xs text-dark-500">已用</div>
          </div>
          <div>
            <div class="text-xl font-bold text-dark-400 font-mono">
              {formatBytes($systemStats.memory_free)}
            </div>
            <div class="text-xs text-dark-500">空闲</div>
          </div>
        </div>
      </div>
    </div>

    <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
      <div class="glass-panel opacity-0 animate-fade-in stagger-2">
        <div class="p-4 border-b border-dark-700/50">
          <h3 class="font-semibold text-white flex items-center gap-2">
            <Activity class="w-5 h-5 text-primary-500" />
            进程列表 (Top 10)
          </h3>
        </div>
        <div class="overflow-x-auto">
          <table class="data-table">
            <thead>
              <tr>
                <th>PID</th>
                <th>名称</th>
                <th>CPU</th>
                <th>内存</th>
              </tr>
            </thead>
            <tbody>
              {#each sortedProcesses as process}
                <tr>
                  <td class="font-mono text-dark-400">{process.pid}</td>
                  <td class="text-white">{process.name}</td>
                  <td>
                    <span class="{process.cpu_usage > 50 ? 'text-danger-500' : process.cpu_usage > 20 ? 'text-warning-500' : 'text-success-500'}">
                      {process.cpu_usage.toFixed(1)}%
                    </span>
                  </td>
                  <td class="text-dark-300">{formatBytes(process.memory_usage * 1024)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </div>

      <div class="glass-panel opacity-0 animate-fade-in stagger-3">
        <div class="p-4 border-b border-dark-700/50">
          <h3 class="font-semibold text-white flex items-center gap-2">
            <HardDrive class="w-5 h-5 text-warning-500" />
            磁盘信息
          </h3>
        </div>
        <div class="p-4 space-y-4">
          {#each disks as disk}
            <div>
              <div class="flex items-center justify-between mb-2">
                <div>
                  <span class="font-medium text-white">{disk.name}</span>
                  <span class="text-dark-500 text-sm ml-2">{disk.mount_point}</span>
                </div>
                <span class="text-dark-400 text-sm">
                  {formatBytes(disk.used_space)} / {formatBytes(disk.total_space)}
                </span>
              </div>
              <div class="progress-bar">
                <div
                  class="progress-bar-fill"
                  class:bg-primary-500="{(disk.used_space / disk.total_space) * 100 < 70}"
                  class:bg-warning-500="{(disk.used_space / disk.total_space) * 100 >= 70 && (disk.used_space / disk.total_space) * 100 < 90}"
                  class:bg-danger-500="{(disk.used_space / disk.total_space) * 100 >= 90}"
                  style="width: {((disk.used_space / disk.total_space) * 100).toFixed(1)}%"
                />
              </div>
            </div>
          {/each}
        </div>
      </div>
    </div>

    <div class="glass-panel p-6 opacity-0 animate-fade-in stagger-4">
      <h3 class="font-semibold text-white mb-4">负载均衡</h3>
      <div class="grid grid-cols-3 gap-6 text-center">
        <div>
          <div class="text-4xl font-bold font-mono text-primary-500">
            {$systemStats.load_average[0].toFixed(2)}
          </div>
          <div class="text-sm text-dark-400 mt-2">1 分钟</div>
        </div>
        <div>
          <div class="text-4xl font-bold font-mono text-success-500">
            {$systemStats.load_average[1].toFixed(2)}
          </div>
          <div class="text-sm text-dark-400 mt-2">5 分钟</div>
        </div>
        <div>
          <div class="text-4xl font-bold font-mono text-warning-500">
            {$systemStats.load_average[2].toFixed(2)}
          </div>
          <div class="text-sm text-dark-400 mt-2">15 分钟</div>
        </div>
      </div>
    </div>
  {/if}
</div>
