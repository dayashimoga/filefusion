<script lang="ts">
  import { STUDIOS, type StudioId } from '$lib/navigation/studios';
  import { navigation } from '$lib/navigation/navigation.svelte';
  import { theme } from '$lib/theme/theme.svelte';
  import StudioIcon from '$lib/components/icons/StudioIcon.svelte';
  import UiIcon from '$lib/components/icons/UiIcon.svelte';
  import { parsePaletteIntent } from './palette_actions';

  interface PaletteCommand {
    id: string;
    title: string;
    description: string;
    studioId?: StudioId;
    icon?: string;
    shortcut?: string;
    category: 'Studio' | 'Action' | 'Settings';
    action: () => void;
  }

  let searchQuery = $state('');
  let selectedIndex = $state(0);
  let inputElement = $state<HTMLInputElement | null>(null);

  // Generate dynamic commands list
  const baseCommands: PaletteCommand[] = [
    // 14 Studios
    ...STUDIOS.map((s) => ({
      id: `studio-${s.id}`,
      title: s.title,
      description: s.description,
      studioId: s.id,
      category: 'Studio' as const,
      action: () => navigation.selectStudio(s.id)
    })),
    // Common Quick Actions
    {
      id: 'action-compress-quick',
      title: 'Compress File / Media',
      description: 'Optimize images, documents, or video with quality constraints',
      studioId: 'compress',
      category: 'Action',
      action: () => navigation.selectStudio('compress')
    },
    {
      id: 'action-convert-pdf',
      title: 'Convert Document to PDF',
      description: 'Convert Word, Excel, Markdown, or Images to searchable PDF',
      studioId: 'convert',
      category: 'Action',
      action: () => navigation.selectStudio('convert')
    },
    {
      id: 'action-inspect-hex',
      title: 'Deep Hex Inspection',
      description: 'Examine raw byte headers, Shannon entropy, and security alerts',
      studioId: 'intelligence',
      category: 'Action',
      action: () => navigation.selectStudio('intelligence')
    },
    {
      id: 'action-archive-pack',
      title: 'Pack Archive (ZIP/TAR)',
      description: 'Create compressed archive with compression level tuning',
      studioId: 'archive',
      category: 'Action',
      action: () => navigation.selectStudio('archive')
    },
    {
      id: 'action-theme-toggle',
      title: 'Toggle Light / Dark Mode',
      description: `Switch interface to ${theme.mode === 'dark' ? 'Light' : 'Dark'} theme`,
      category: 'Settings',
      action: () => theme.toggleTheme()
    }
  ];

  let filteredCommands = $derived(() => {
    const q = searchQuery.trim().toLowerCase();
    const intent = parsePaletteIntent(searchQuery);
    const smartCmds: PaletteCommand[] = intent
      ? [
          {
            id: intent.id,
            title: intent.label,
            description: intent.detail,
            studioId: intent.targetStudio === 'preview' ? 'workspace' : intent.targetStudio,
            category: 'Action',
            action: () => {
              if (intent.targetStudio === 'preview') {
                navigation.openPreview();
              } else {
                navigation.selectStudio(intent.targetStudio);
              }
            }
          }
        ]
      : [];
    if (!q) return baseCommands;
    const matched = baseCommands.filter(
      (cmd) =>
        cmd.title.toLowerCase().includes(q) ||
        cmd.description.toLowerCase().includes(q) ||
        cmd.category.toLowerCase().includes(q)
    );
    return [...smartCmds, ...matched];
  });

  // Focus input when modal opens
  $effect(() => {
    if (navigation.isCommandPaletteOpen && inputElement) {
      inputElement.focus();
      searchQuery = '';
      selectedIndex = 0;
    }
  });

  function handleKeydown(e: KeyboardEvent) {
    if (!navigation.isCommandPaletteOpen) {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        navigation.openCommandPalette();
      }
      return;
    }

    const items = filteredCommands();

    if (e.key === 'Escape') {
      e.preventDefault();
      navigation.closeCommandPalette();
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      selectedIndex = (selectedIndex + 1) % Math.max(1, items.length);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      selectedIndex = (selectedIndex - 1 + items.length) % Math.max(1, items.length);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      if (items[selectedIndex]) {
        executeCommand(items[selectedIndex]);
      }
    }
  }

  function executeCommand(cmd: PaletteCommand) {
    cmd.action();
    navigation.closeCommandPalette();
  }
  function handleBackdropClick(e: MouseEvent) {
    if (e.target === e.currentTarget) {
      navigation.closeCommandPalette();
    }
  }

  function handleBackdropKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      navigation.closeCommandPalette();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if navigation.isCommandPaletteOpen}
  <div
    class="palette-backdrop"
    role="presentation"
    onclick={handleBackdropClick}
    onkeydown={handleBackdropKeydown}
  >
    <!-- Accessible Dialog -->
    <div
      class="palette-dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Command Palette"
      tabindex="-1"
    >
      <!-- Search Input Bar -->
      <div class="search-bar">
        <UiIcon name="search" size={20} color="var(--ff-primary)" />
        <input
          bind:this={inputElement}
          type="text"
          class="palette-input"
          placeholder="Type a command or studio name..."
          bind:value={searchQuery}
          aria-autocomplete="list"
          aria-controls="command-list"
          aria-activedescendant={`cmd-item-${selectedIndex}`}
        />
        <button
          type="button"
          class="esc-badge"
          aria-label="Close command palette (Escape)"
          onclick={() => navigation.closeCommandPalette()}
        >
          ESC
        </button>
      </div>

      <!-- Commands List -->
      <div id="command-list" class="command-list" role="listbox">
        {#each filteredCommands() as cmd, i}
          <button
            type="button"
            id={`cmd-item-${i}`}
            class="command-item"
            class:selected={i === selectedIndex}
            role="option"
            aria-selected={i === selectedIndex}
            onclick={() => executeCommand(cmd)}
            onmouseenter={() => (selectedIndex = i)}
          >
            <div class="cmd-icon-box">
              {#if cmd.studioId}
                <StudioIcon
                  id={cmd.studioId}
                  size={18}
                  color={i === selectedIndex ? 'var(--ff-primary)' : 'currentColor'}
                />
              {:else}
                <UiIcon
                  name={cmd.category === 'Settings' ? 'sun' : 'sparkles'}
                  size={18}
                  color={i === selectedIndex ? 'var(--ff-primary)' : 'currentColor'}
                />
              {/if}
            </div>

            <div class="cmd-text-box">
              <span class="cmd-title">{cmd.title}</span>
              <span class="cmd-desc">{cmd.description}</span>
            </div>

            <span class="category-badge">{cmd.category}</span>
          </button>
        {:else}
          <div class="empty-state">
            <UiIcon name="alert" size={24} color="var(--ff-text-muted)" />
            <span>No matching commands or studios found for "{searchQuery}"</span>
          </div>
        {/each}
      </div>

      <!-- Footer Help Hint -->
      <div class="palette-footer">
        <span class="footer-hint">Use <kbd>&uarr;</kbd> <kbd>&darr;</kbd> to navigate, <kbd>&crarr;</kbd> to select, <kbd>ESC</kbd> to close</span>
      </div>
    </div>
  </div>
{/if}

<style>
  .palette-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.7);
    backdrop-filter: blur(8px);
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 15vh;
    z-index: 100;
    animation: fadeIn 0.15s ease-out;
  }

  .palette-dialog {
    width: 100%;
    max-width: 620px;
    background: color-mix(in srgb, var(--ff-surface) 92%, transparent);
    backdrop-filter: blur(18px);
    border: 1px solid var(--ff-border);
    border-radius: var(--ff-radius-lg);
    box-shadow: var(--ff-specular-top), var(--ff-shadow-lg), 0 0 32px rgba(0, 240, 255, 0.14);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    animation: scaleUp 0.15s cubic-bezier(0.16, 1, 0.3, 1);
  }

  .search-bar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px 20px;
    border-bottom: 1px solid var(--ff-border);
  }

  .palette-input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    font-size: 1.0625rem;
    color: var(--ff-text-primary);
  }

  .palette-input::placeholder {
    color: var(--ff-text-muted);
  }

  .esc-badge {
    padding: 2px 6px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-surface-card);
    border: 1px solid var(--ff-border);
    font-size: 0.6875rem;
    font-family: var(--ff-font-mono);
    color: var(--ff-text-muted);
    cursor: pointer;
    transition: background-color var(--ff-transition-speed);
  }

  .esc-badge:hover {
    background: var(--ff-surface-hover);
    color: var(--ff-text-primary);
  }

  .command-list {
    max-height: 380px;
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .command-item {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border-radius: var(--ff-radius-md);
    cursor: pointer;
    transition: background-color var(--ff-transition-speed);
    text-align: left;
    width: 100%;
    border: none;
    background: none;
  }

  .command-item.selected {
    background: var(--ff-surface-card);
    box-shadow: inset 2px 0 0 var(--ff-primary);
  }

  .cmd-icon-box {
    width: 32px;
    height: 32px;
    border-radius: var(--ff-radius-sm);
    background: var(--ff-bg);
    border: 1px solid var(--ff-border);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .cmd-text-box {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .cmd-title {
    font-size: 0.875rem;
    font-weight: 600;
    color: var(--ff-text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .cmd-desc {
    font-size: 0.75rem;
    color: var(--ff-text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .category-badge {
    padding: 2px 8px;
    border-radius: var(--ff-radius-full);
    background: var(--ff-bg);
    border: 1px solid var(--ff-border);
    font-size: 0.6875rem;
    color: var(--ff-text-muted);
  }

  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 32px 16px;
    color: var(--ff-text-muted);
    font-size: 0.875rem;
  }

  .palette-footer {
    padding: 10px 16px;
    border-top: 1px solid var(--ff-border);
    background: var(--ff-surface-card);
  }

  .footer-hint {
    font-size: 0.75rem;
    color: var(--ff-text-muted);
  }

  .footer-hint kbd {
    padding: 1px 4px;
    border-radius: 3px;
    background: var(--ff-surface);
    border: 1px solid var(--ff-border);
    font-family: var(--ff-font-mono);
  }

  @keyframes fadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
  }

  @keyframes scaleUp {
    from { transform: scale(0.96); opacity: 0; }
    to { transform: scale(1); opacity: 1; }
  }
</style>
