<script lang="ts">
  export let value: number;
  export let size = 120;
  export let strokeWidth = 8;
  export let color = '#3b82f6';
  export let label: string;

  $: radius = (size - strokeWidth) / 2;
  $: circumference = 2 * Math.PI * radius;
  $: offset = circumference - (Math.min(value, 100) / 100) * circumference;
</script>

<div class="flex flex-col items-center gap-2">
  <div class="relative" style="width: {size}px; height: {size}px;">
    <svg width={size} height={size} class="-rotate-90">
      <circle
        cx={size / 2}
        cy={size / 2}
        r={radius}
        fill="none"
        stroke="#334155"
        stroke-width={strokeWidth}
      />
      <circle
        cx={size / 2}
        cy={size / 2}
        r={radius}
        fill="none"
        stroke={color}
        stroke-width={strokeWidth}
        stroke-linecap="round"
        stroke-dasharray={circumference}
        stroke-dashoffset={offset}
        class="transition-all duration-700 ease-out"
      />
    </svg>
    <div class="absolute inset-0 flex items-center justify-center flex-col">
      <span class="text-2xl font-bold font-mono text-white">{value.toFixed(1)}%</span>
    </div>
  </div>
  <span class="text-sm text-dark-400">{label}</span>
</div>
