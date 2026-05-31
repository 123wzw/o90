<script lang="ts">
  import { onMount } from 'svelte';
  import { RefreshCw, Check, Download, AlertCircle, Code2 } from 'lucide-svelte';
  import LoadingSpinner from '@/components/LoadingSpinner.svelte';
  import {
    checkNodeManager,
    listNodeVersions,
    switchNodeVersion,
    installNodeVersion
  } from '@/utils/tauri';
  import {
    nodeManager,
    nodeVersions,
    isLoading,
    withLoading,
    setError
  } from '@/stores/appStore';
  import type { NodeVersion } from '@/types';

  let newVersion = '';

  async function refreshData() {
    await withLoading(async () => {
      $nodeManager = await checkNodeManager();
      if ($nodeManager?.is_installed) {
        $nodeVersions = await listNodeVersions();
      }
    });
  }

  async function handleSwitch(version: string) {
    const success = await switchNodeVersion(version);
    if (success) {
      await refreshData();
    }
  }

  async function handleInstall() {
    if (!newVersion.trim()) {
      setError('请输入版本号');
      return;
    }
    const success = await installNodeVersion(newVersion.trim());
    if (success) {
      newVersion = '';
      await refreshData();
    }
  }

  onMount(refreshData);
</script>

<div class="p-6 space-y-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-2xl font-bold text-white">Node.js 版本管理</h1>
      <p class="text-dark-400 mt-1">管理本地 Node.js 版本</p>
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

  {#if $nodeManager}
    <div class="glass-panel p-4 flex items-center gap-4">
      <div class="p-3 rounded-xl bg-primary-500/10">
        <Code2 class="w-6 h-6 text-primary-500" />
      </div>
      <div class="flex-1">
        <div class="flex items-center gap-2">
          <span class="font-medium text-white">版本管理器</span>
          <span class="badge text-primary-500 bg-primary-500/10">
            {$nodeManager.name || '未检测到'}
          </span>
        </div>
        <p class="text-sm text-dark-400 mt-1">
          {#if $nodeManager.is_installed}
            版本: {$nodeManager.version} · 路径: {$nodeManager.path}
          {:else}
            未检测到 nvm 或 fnm，请先安装版本管理器
          {/if}
        </p>
      </div>
    </div>
  {/if}

  {#if $nodeManager?.is_installed}
    <div class="glass-panel p-4">
      <h3 class="font-semibold text-white mb-4">安装新版本</h3>
      <div class="flex gap-3">
        <input
          type="text"
          class="input-field flex-1"
          placeholder="例如: 20.10.0"
          bind:value={newVersion}
        />
        <button class="btn-primary" on:click={handleInstall} disabled={$isLoading}>
          <Download class="w-4 h-4" />
          安装
        </button>
      </div>
    </div>

    <div class="space-y-3">
      {#if $nodeVersions.length === 0}
        <div class="glass-panel p-8 text-center">
          <AlertCircle class="w-12 h-12 text-warning-500 mx-auto mb-4" />
          <p class="text-dark-400">暂无已安装的 Node.js 版本</p>
        </div>
      {:else}
        {#each $nodeVersions as version}
          <div
            role="button"
            tabindex="0"
            class="version-card"
            class:active="{version.is_current}"
            on:click={() => !version.is_current && handleSwitch(version.version)}
            on:keydown={(e) => (e.key === 'Enter' || e.key === ' ') && !version.is_current && handleSwitch(version.version)}
          >
            <div class="flex items-center gap-4">
              <div
                class="w-10 h-10 rounded-xl flex items-center justify-center {version.is_current ? 'bg-primary-500/20' : 'bg-dark-700'}"
              >
                <span
                  class="font-mono font-bold {version.is_current ? 'text-primary-500' : 'text-dark-400'}"
                >
                  {version.version.split('.')[0]}
                </span>
              </div>
              <div>
                <div class="flex items-center gap-2">
                  <span class="font-medium text-white">v{version.version}</span>
                  {#if version.is_current}
                    <span class="badge text-success-500 bg-success-500/10">
                      <Check class="w-3 h-3 mr-1" />
                      当前版本
                    </span>
                  {/if}
                  {#if version.is_default && !version.is_current}
                    <span class="badge text-dark-400 bg-dark-700">默认</span>
                  {/if}
                </div>
                {#if version.path}
                  <p class="text-xs text-dark-500 mt-1 font-mono">{version.path}</p>
                {/if}
              </div>
            </div>
            {#if !version.is_current}
              <button class="btn-secondary btn-sm">切换</button>
            {/if}
          </div>
        {/each}
      {/if}
    </div>
  {/if}
</div>
