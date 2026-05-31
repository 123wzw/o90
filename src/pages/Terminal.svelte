<script lang="ts">
  import { Terminal as TerminalIcon } from 'lucide-svelte';
  import Terminal from '@/components/Terminal.svelte';
</script>

<div class="flex flex-col h-full p-6">
  <div class="flex items-center gap-3 mb-4">
    <TerminalIcon class="w-8 h-8 text-primary-500" />
    <div>
      <h1 class="text-2xl font-bold text-white">终端</h1>
      <p class="text-dark-400">在应用内执行 Shell 命令</p>
    </div>
  </div>

  <div class="flex-1 min-h-0">
    <Terminal />
  </div>
</div>
