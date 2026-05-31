<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { Line } from 'svelte-chartjs';
  import {
    Chart as ChartJS,
    CategoryScale,
    LinearScale,
    PointElement,
    LineElement,
    Title,
    Tooltip,
    Legend,
    Filler
  } from 'chart.js';

  ChartJS.register(
    CategoryScale,
    LinearScale,
    PointElement,
    LineElement,
    Title,
    Tooltip,
    Legend,
    Filler
  );

  export let data: number[];
  export let label: string;
  export let color: string;
  export let maxPoints = 30;

  let chartData: any;
  let chartOptions: any;

  $: {
    const labels = data.slice(-maxPoints).map((_, i) => '');
    chartData = {
      labels,
      datasets: [
        {
          label,
          data: data.slice(-maxPoints),
          borderColor: color,
          backgroundColor: `${color}20`,
          borderWidth: 2,
          fill: true,
          tension: 0.4,
          pointRadius: 0,
          pointHoverRadius: 4,
          pointHoverBackgroundColor: color
        }
      ]
    };
  }

  chartOptions = {
    responsive: true,
    maintainAspectRatio: false,
    plugins: {
      legend: {
        display: false
      },
      tooltip: {
        backgroundColor: '#1e293b',
        titleColor: '#f1f5f9',
        bodyColor: '#cbd5e1',
        borderColor: '#334155',
        borderWidth: 1,
        padding: 12,
        displayColors: false,
        callbacks: {
          label: (context: any) => `${context.parsed.y.toFixed(1)}%`
        }
      }
    },
    scales: {
      x: {
        display: false
      },
      y: {
        min: 0,
        max: 100,
        grid: {
          color: '#33415550'
        },
        ticks: {
          color: '#64748b',
          callback: (value: any) => `${value}%`
        }
      }
    },
    interaction: {
      intersect: false,
      mode: 'index'
    }
  };
</script>

<div class="w-full h-48">
  <Line data={chartData} options={chartOptions} />
</div>
