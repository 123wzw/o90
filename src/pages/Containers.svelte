<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { Play, Square, RotateCcw, Trash2, FileText, RefreshCw, Box, AlertCircle } from 'lucide-svelte';
  import StatusBadge from '@/components/StatusBadge.svelte';
  import LoadingSpinner from '@/components/LoadingSpinner.svelte';
  import { formatUptime, truncateId } from '@/utils/format';
  import {
    checkDockerStatus,
    listContainers,
    startContainer,
    stopContainer,
    restartContainer,
    removeContainer,
    getContainerLogs
  } from '@/utils/tauri';
  import {
    containers,
    dockerStatus,
    selectedContainer,
    isLoading,
    withLoading,
    setError
  } from '@/stores/appStore';
  import type { Container, ContainerLogEntry } from '@/types';

  let showLogs = false;
  let containerLogs: ContainerLogEntry[] = [];
  let selectedLogsContainer: Container | null = null;
  let refreshInterval: number;

  async function refreshData() {
    await withLoading(async () => {
      $dockerStatus = await checkDockerStatus();
      if ($dockerStatus?.is_running) {
        $containers = await listContainers();
      }
    });
  }

  async function handleStart(container: Container) {
    const success = await startContainer(container.id);
    if (success) {
      await refreshData();
    }
  }

  async function handleStop(container: Container) {
    const success = await stopContainer(container.id);
    if (success) {
      await refreshData();
    }
  }

  async function handleRestart(container: Container) {
    const success = await restartContainer(container.id);
    if (success) {
      await refreshData();
    }
  }

  async function handleRemove(container: Container) {
    if (container.state === 'running') {
      if (!confirm(`容器 ${container.name} 正在运行，将先优雅停止再删除。确认？`)) {
        return;
      }
    } else {
      if (!confirm(`确定要删除容器 ${container.name} 吗？`)) {
        return;
      }
    }
    const success = await removeContainer(container.id);
    if (success) {
      await refreshData();
    }
  }

  async function handleViewLogs(container: Container) {
    try {
      containerLogs = await getContainerLogs(container.id, 100);
      selectedLogsContainer = container;
      showLogs = true;
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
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
</script>

<div class="p-6 space-y-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-2xl font-bold text-white">容器管理</h1>
      <p class="text-dark-400 mt-1">管理本地 Docker 容器</p>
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

  {#if !$dockerStatus?.is_installed}
    <div class="glass-panel p-8 text-center">
      <AlertCircle class="w-12 h-12 text-warning-500 mx-auto mb-4" />
      <h3 class="text-lg font-semibold text-white mb-2">未检测到 Docker</h3>
      <p class="text-dark-400">请先安装并启动 Docker Desktop</p>
    </div>
  {:else if !$dockerStatus?.is_running}
    <div class="glass-panel p-8 text-center">
      <AlertCircle class="w-12 h-12 text-warning-500 mx-auto mb-4" />
      <h3 class="text-lg font-semibold text-white mb-2">Docker 未运行</h3>
      <p class="text-dark-400">请启动 Docker 服务后刷新</p>
    </div>
  {:else}
    <div class="glass-panel overflow-hidden">
      <div class="overflow-x-auto">
        <table class="data-table">
          <thead>
            <tr>
              <th>名称</th>
              <th>ID</th>
              <th>镜像</th>
              <th>状态</th>
              <th>端口</th>
              <th>创建时间</th>
              <th>操作</th>
            </tr>
          </thead>
          <tbody>
            {#if $containers.length === 0}
              <tr>
                <td colspan="7" class="text-center py-12 text-dark-400">
                  <Box class="w-12 h-12 mx-auto mb-4 opacity-50" />
                  <p>暂无容器</p>
                </td>
              </tr>
            {:else}
              {#each $containers as container}
                <tr class="group">
                  <td class="font-medium text-white">{container.name}</td>
                  <td class="font-mono text-sm text-dark-400">{truncateId(container.id)}</td>
                  <td class="text-dark-300 font-mono text-sm">{container.image}</td>
                  <td><StatusBadge state={container.state} /></td>
                  <td class="font-mono text-sm text-dark-400">
                    {#each container.ports as port, i}
                      {#if port.public_port}
                        <span class="inline-block bg-dark-700/50 px-2 py-0.5 rounded mr-1 mb-1">
                          {port.public_port} → {port.private_port}
                        </span>
                      {/if}
                    {/each}
                  </td>
                  <td class="text-dark-400 text-sm">{formatUptime(container.created)}</td>
                  <td>
                    <div class="flex items-center gap-1">
                      {#if container.state !== 'running'}
                        <button
                          class="p-2 rounded-lg hover:bg-success-500/20 text-success-500 transition-colors"
                          on:click={() => handleStart(container)}
                          title="启动"
                        >
                          <Play class="w-4 h-4" />
                        </button>
                      {:else}
                        <button
                          class="p-2 rounded-lg hover:bg-danger-500/20 text-danger-500 transition-colors"
                          on:click={() => handleStop(container)}
                          title="停止"
                        >
                          <Square class="w-4 h-4" />
                        </button>
                      {/if}
                      <button
                        class="p-2 rounded-lg hover:bg-primary-500/20 text-primary-500 transition-colors"
                        on:click={() => handleRestart(container)}
                        title="重启"
                      >
                        <RotateCcw class="w-4 h-4" />
                      </button>
                      <button
                        class="p-2 rounded-lg hover:bg-primary-500/20 text-primary-500 transition-colors"
                        on:click={() => handleViewLogs(container)}
                        title="日志"
                      >
                        <FileText class="w-4 h-4" />
                      </button>
                      <button
                        class="p-2 rounded-lg hover:bg-danger-500/20 text-danger-500 transition-colors"
                        on:click={() => handleRemove(container)}
                        title="删除"
                      >
                        <Trash2 class="w-4 h-4" />
                      </button>
                    </div>
                  </td>
                </tr>
              {/each}
            {/if}
          </tbody>
        </table>
      </div>
    </div>
  {/if}

  {#if showLogs && selectedLogsContainer}
    <div class="fixed inset-0 bg-dark-950/80 backdrop-blur-sm flex items-center justify-center z-50 p-4">
      <div class="glass-panel w-full max-w-4xl max-h-[80vh] flex flex-col">
        <div class="p-4 border-b border-dark-700/50 flex items-center justify-between">
          <h3 class="font-semibold text-white">容器日志 - {selectedLogsContainer.name}</h3>
          <button class="btn-secondary btn-sm" on:click={() => showLogs = false}>
            关闭
          </button>
        </div>
        <div class="flex-1 overflow-auto p-4 bg-dark-900/50 font-mono text-sm">
          {#if containerLogs.length === 0}
            <p class="text-dark-500">暂无日志</p>
          {:else}
            {#each containerLogs as log}
              <div class="mb-1">
                <span class="text-dark-500">{log.timestamp}</span>
                <span class="text-dark-300 ml-2">{log.message}</span>
              </div>
            {/each}
          {/if}
        </div>
      </div>
    </div>
  {/if}
</div>
