<script lang="ts">
  import { X, AlertTriangle } from 'lucide-svelte';
  import { error } from '@/stores/appStore';
</script>

{#if $error}
  <div class="fixed top-4 right-4 z-50 animate-slide-up">
    <div class="glass-panel bg-danger-500/20 border-danger-500/50 px-4 py-3 flex items-center gap-3 max-w-md">
      <AlertTriangle class="w-5 h-5 text-danger-500 flex-shrink-0" />
      <p class="text-sm text-danger-100 flex-1">{$error}</p>
      <button
        class="p-1 rounded hover:bg-dark-700/50 transition-colors text-dark-400 hover:text-white"
        on:click={() => $error = null}
      >
        <X class="w-4 h-4" />
      </button>
    </div>
  </div>
{/if}
