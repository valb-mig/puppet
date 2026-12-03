<script lang="ts">
  import Icon from './Icon.svelte'
  import { viewer } from './viewer.svelte'

  let dialog: HTMLDialogElement

  $effect(() => {
    if (viewer.src && !dialog.open) dialog.showModal()
    if (!viewer.src && dialog.open) dialog.close()
  })
</script>

<dialog bind:this={dialog} onclose={() => (viewer.src = '')} onclick={() => (viewer.src = '')}>
  {#if viewer.src}<img src={viewer.src} alt="" decoding="async" />{/if}
  <button aria-label="Fechar"><Icon name="close" size={20} /></button>
</dialog>

<style>
  dialog {
    position: fixed;
    inset: 0;
    width: 100%;
    max-width: none;
    height: 100%;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    background: transparent;
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.94);
  }

  dialog[open] {
    display: grid;
    place-items: center;
    animation: enter 0.2s var(--ease) both;
  }

  img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }

  button {
    position: absolute;
    top: calc(12px + env(safe-area-inset-top));
    right: 12px;
    display: grid;
    width: 40px;
    height: 40px;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.12);
  }
</style>
