<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { RefreshCw, Box, Code2, Activity, Cpu, HardDrive, MemoryStick } from 'lucide-svelte';
  import StatusBadge from '@/components/StatusBadge.svelte';
  import ProgressRing from '@/components/ProgressRing.svelte';
  import LoadingSpinner from '@/components/LoadingSpinner.svelte';
  import { formatBytes, formatPercent } from '@/utils/format';
  import {
    checkDockerStatus,
    listContainers,
    getCurrentNodeVersion,
    getCurrentPythonVersion,
    getSystemStats
  } from '@/utils/tauri';
  import {
    containers,
    dockerStatus,
    systemStats,
    currentNodeVersion,
    currentPythonVersion,
    runningContainersCount,
    stoppedContainersCount,
    withLoading,
    isLoading,
    addStatsHistory,
    statsHistory
  } from '@/stores/appStore';

  let refreshInterval: number;

  async function refreshData() {
    await withLoading(async () => {
      $dockerStatus = await checkDockerStatus();
      if ($dockerStatus?.is_running) {
        $containers = await listContainers();
      }
      $currentNodeVersion = await getCurrentNodeVersion();
      $currentPythonVersion = await getCurrentPythonVersion();
      $systemStats = await getSystemStats();
      if ($systemStats) {
        addStatsHistory($systemStats);
      }
    });
  }

  onMount(async () => {
    await refreshData();
    refreshInterval = window.setInterval(refreshData, 5000);
  });

  onDestroy(() => {
    if (refreshInterval) {
      clearInterval(refreshInterval);
    }
  });

  $: memoryPercent = $systemStats
    ? (($systemStats.memory_used / $systemStats.memory_total) * 100)
    : 0;
  $: diskPercent = $systemStats
    ? (($systemStats.disk_used / $systemStats.disk_total) * 100)
    : 0;
</script>

<div class="p-6 space-y-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-2xl font-bold text-white">仪表盘</h1>
      <p class="text-dark-400 mt-1">本地开发环境概览</p>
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

  <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
    <div class="stat-card opacity-0 animate-fade-in stagger-1">
      <div class="flex items-center justify-between">
        <div class="p-2 rounded-lg bg-primary-500/10">
          <Box class="w-5 h-5 text-primary-500" />
        </div>
        {#if $dockerStatus}
          <StatusBadge state={$dockerStatus.is_running ? 'running' : 'stopped'} />
        {/if}
      </div>
      <div class="stat-value">{$runningContainersCount}</div>
      <div class="stat-label">运行中容器</div>
      <div class="text-xs text-dark-500">
        共 {$containers.length} 个容器，{$stoppedContainersCount} 个已停止
      </div>
    </div>

    <div class="stat-card opacity-0 animate-fade-in stagger-2">
      <div class="flex items-center justify-between">
        <div class="p-2 rounded-lg bg-success-500/10">
          <Code2 class="w-5 h-5 text-success-500" />
        </div>
        <span class="badge text-success-500 bg-success-500/10">Node.js</span>
      </div>
      <div class="stat-value">{$currentNodeVersion || '-'}</div>
      <div class="stat-label">当前 Node 版本</div>
      <div class="text-xs text-dark-500">
        {#if $currentNodeVersion}
          运行中
        {:else}
          未检测到
        {/if}
      </div>
    </div>

    <div class="stat-card opacity-0 animate-fade-in stagger-3">
      <div class="flex items-center justify-between">
        <div class="p-2 rounded-lg bg-warning-500/10">
          <Code2 class="w-5 h-5 text-warning-500" />
        </div>
        <span class="badge text-warning-500 bg-warning-500/10">Python</span>
      </div>
      <div class="stat-value">{$currentPythonVersion || '-'}</div>
      <div class="stat-label">当前 Python 版本</div>
      <div class="text-xs text-dark-500">
        {#if $currentPythonVersion}
          运行中
        {:else}
          未检测到
        {/if}
      </div>
    </div>

    <div class="stat-card opacity-0 animate-fade-in stagger-4">
      <div class="flex items-center justify-between">
        <div class="p-2 rounded-lg bg-danger-500/10">
          <Activity class="w-5 h-5 text-danger-500" />
        </div>
        <span class="badge text-danger-500 bg-danger-500/10">System</span>
      </div>
      <div class="stat-value">{$systemStats?.cpu_usage.toFixed(1) || '-'}%</div>
      <div class="stat-label">CPU 使用率</div>
      <div class="text-xs text-dark-500">
        {#if $systemStats}
          负载: {$systemStats.load_average[0].toFixed(2)}
        {/if}
      </div>
    </div>
  </div>

  {#if $systemStats}
    <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
      <div class="chart-container opacity-0 animate-fade-in stagger-4">
        <div class="flex items-center gap-2 mb-4">
          <Cpu class="w-5 h-5 text-primary-500" />
          <h3 class="font-semibold text-white">CPU</h3>
        </div>
        <ProgressRing
          value={$systemStats.cpu_usage}
          color="#3b82f6"
          label="处理器"
        />
      </div>

      <div class="chart-container opacity-0 animate-fade-in stagger-5">
        <div class="flex items-center gap-2 mb-4">
          <MemoryStick class="w-5 h-5 text-success-500" />
          <h3 class="font-semibold text-white">内存</h3>
        </div>
        <ProgressRing
          value={memoryPercent}
          color="#10b981"
          label="内存"
        />
        <div class="mt-4 text-center">
          <span class="text-sm text-dark-400">
            {formatBytes($systemStats.memory_used)} / {formatBytes($systemStats.memory_total)}
          </span>
        </div>
      </div>

      <div class="chart-container opacity-0 animate-fade-in stagger-6">
        <div class="flex items-center gap-2 mb-4">
          <HardDrive class="w-5 h-5 text-warning-500" />
          <h3 class="font-semibold text-white">磁盘</h3>
        </div>
        <ProgressRing
          value={diskPercent}
          color="#f59e0b"
          label="存储"
        />
        <div class="mt-4 text-center">
          <span class="text-sm text-dark-400">
            {formatBytes($systemStats.disk_used)} / {formatBytes($systemStats.disk_total)}
          </span>
        </div>
      </div>
    </div>
  {/if}

  {#if $containers.length > 0}
    <div class="glass-panel opacity-0 animate-fade-in stagger-5">
      <div class="p-4 border-b border-dark-700/50">
        <h3 class="font-semibold text-white">容器状态</h3>
      </div>
      <div class="overflow-x-auto">
        <table class="data-table">
          <thead>
            <tr>
              <th>名称</th>
              <th>镜像</th>
              <th>状态</th>
              <th>端口</th>
            </tr>
          </thead>
          <tbody>
            {#each $containers.slice(0, 5) as container}
              <tr>
                <td class="font-medium text-white">{container.name}</td>
                <td class="text-dark-300 font-mono text-sm">{container.image}</td>
                <td><StatusBadge state={container.state} /></td>
                <td class="font-mono text-sm text-dark-400">
                  {#each container.ports as port, i}
                    {#if port.public_port}
                      {port.public_port}:{port.private_port}
                      {#if i < container.ports.length - 1}, {/if}
                    {/if}
                  {/each}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
  {/if}
</div>
