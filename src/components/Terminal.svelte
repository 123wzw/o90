<script lang="ts">
  import 'xterm/css/xterm.css';
  import { onMount, onDestroy } from 'svelte';
  import { Terminal } from 'xterm';
  import { FitAddon } from '@xterm/addon-fit';
  import { WebLinksAddon } from '@xterm/addon-web-links';
  import { Command } from '@tauri-apps/plugin-shell';

  let terminalElement: HTMLDivElement;
  let terminal: Terminal;
  let fitAddon: FitAddon;
  let commandHistory: string[] = [];
  let historyIndex = -1;
  let currentInput = '';
  let cursorPosition = 0;

  function getShell(): string {
    if (navigator.userAgent.includes('Win')) {
      return 'powershell.exe';
    }
    if (navigator.userAgent.includes('Mac')) {
      return 'zsh';
    }
    return 'bash';
  }

  async function executeCommand(cmd: string) {
    try {
      const shell = getShell();
      let result;

      if (navigator.userAgent.includes('Win')) {
        result = await Command.create(shell, ['-NoProfile', '-Command', cmd]).execute();
      } else {
        result = await Command.create(shell, ['-c', cmd]).execute();
      }

      if (result.stdout) {
        terminal.write('\r\n' + result.stdout);
      }
      if (result.stderr) {
        terminal.write('\r\n\x1b[31m' + result.stderr + '\x1b[0m');
      }
    } catch (error) {
      terminal.write('\r\n\x1b[31mError: ' + error + '\x1b[0m');
    }
    writePrompt();
  }

  function writePrompt() {
    terminal.write('\r\n$ ');
  }

  function handleKey(event: { key: string; domEvent: KeyboardEvent }) {
    const key = event.key;
    const domEvent = event.domEvent;

    if (key.length === 1 && !domEvent.ctrlKey && !domEvent.metaKey) {
      currentInput = currentInput.slice(0, cursorPosition) + key + currentInput.slice(cursorPosition);
      cursorPosition++;
      terminal.write(key);
    } else if (domEvent.key === 'Backspace') {
      if (cursorPosition > 0) {
        cursorPosition--;
        currentInput = currentInput.slice(0, cursorPosition) + currentInput.slice(cursorPosition + 1);
        terminal.write('\b \b');
      }
    } else if (domEvent.key === 'Enter') {
      if (currentInput.trim()) {
        commandHistory.push(currentInput);
        historyIndex = commandHistory.length;
        terminal.write('\r\n');
        executeCommand(currentInput);
        currentInput = '';
        cursorPosition = 0;
      } else {
        writePrompt();
      }
    } else if (domEvent.key === 'ArrowUp') {
      if (historyIndex > 0) {
        historyIndex--;
        clearCurrentLine();
        currentInput = commandHistory[historyIndex];
        cursorPosition = currentInput.length;
        terminal.write(currentInput);
      }
      domEvent.preventDefault();
    } else if (domEvent.key === 'ArrowDown') {
      if (historyIndex < commandHistory.length - 1) {
        historyIndex++;
        clearCurrentLine();
        currentInput = commandHistory[historyIndex] || '';
        cursorPosition = currentInput.length;
        terminal.write(currentInput);
      } else if (historyIndex === commandHistory.length - 1) {
        historyIndex++;
        clearCurrentLine();
        currentInput = '';
        cursorPosition = 0;
      }
      domEvent.preventDefault();
    } else if (domEvent.key === 'ArrowLeft') {
      if (cursorPosition > 0) {
        cursorPosition--;
        terminal.write('\x1b[D');
      }
    } else if (domEvent.key === 'ArrowRight') {
      if (cursorPosition < currentInput.length) {
        cursorPosition++;
        terminal.write('\x1b[C');
      }
    } else if (domEvent.key === 'Home') {
      while (cursorPosition > 0) {
        cursorPosition--;
        terminal.write('\x1b[D');
      }
    } else if (domEvent.key === 'End') {
      while (cursorPosition < currentInput.length) {
        cursorPosition++;
        terminal.write('\x1b[C');
      }
    } else if (domEvent.ctrlKey && domEvent.key.toLowerCase() === 'l') {
      terminal.clear();
      writePrompt();
      domEvent.preventDefault();
    } else if (domEvent.ctrlKey && domEvent.key.toLowerCase() === 'c') {
      terminal.write('^C\r\n');
      currentInput = '';
      cursorPosition = 0;
      writePrompt();
      domEvent.preventDefault();
    }
  }

  function clearCurrentLine() {
    while (cursorPosition > 0) {
      terminal.write('\b \b');
      cursorPosition--;
    }
    for (let i = 0; i < currentInput.length; i++) {
      terminal.write(' \b');
    }
  }

  onMount(() => {
    terminal = new Terminal({
      fontFamily: '"JetBrains Mono", "Consolas", monospace',
      fontSize: 13,
      lineHeight: 1.2,
      cursorBlink: true,
      cursorStyle: 'block',
      theme: {
        background: '#020617',
        foreground: '#e2e8f0',
        cursor: '#3b82f6',
        cursorAccent: '#020617',
        selectionBackground: '#1e40af',
        black: '#020617',
        brightBlack: '#64748b',
        red: '#ef4444',
        brightRed: '#f87171',
        green: '#10b981',
        brightGreen: '#34d399',
        yellow: '#f59e0b',
        brightYellow: '#fbbf24',
        blue: '#3b82f6',
        brightBlue: '#60a5fa',
        magenta: '#a855f7',
        brightMagenta: '#c084fc',
        cyan: '#06b6d4',
        brightCyan: '#22d3ee',
        white: '#e2e8f0',
        brightWhite: '#f8fafc',
      },
      convertEol: true,
      scrollback: 10000,
    });

    fitAddon = new FitAddon();
    const webLinksAddon = new WebLinksAddon();

    terminal.loadAddon(fitAddon);
    terminal.loadAddon(webLinksAddon);

    terminal.open(terminalElement);
    fitAddon.fit();

    terminal.writeln('DevBox Terminal');
    terminal.writeln('Type a command and press Enter to execute.');
    terminal.writeln('Use Ctrl+L to clear, Ctrl+C to cancel.');
    terminal.writeln('');
    writePrompt();

    terminal.onKey(handleKey);

    const resizeObserver = new ResizeObserver(() => {
      fitAddon.fit();
    });
    resizeObserver.observe(terminalElement);
  });

  onDestroy(() => {
    if (terminal) {
      terminal.dispose();
    }
  });
</script>

<div class="flex flex-col h-full bg-dark-950 rounded-lg overflow-hidden border border-dark-700/50">
  <div class="flex items-center gap-2 px-4 py-2 bg-dark-800/50 border-b border-dark-700/50">
    <div class="flex gap-1.5">
      <div class="w-3 h-3 rounded-full bg-danger-500" />
      <div class="w-3 h-3 rounded-full bg-warning-500" />
      <div class="w-3 h-3 rounded-full bg-success-500" />
    </div>
    <span class="ml-4 text-sm text-dark-400 font-mono">Terminal</span>
  </div>
  <div bind:this={terminalElement} class="flex-1 overflow-hidden" />
</div>
