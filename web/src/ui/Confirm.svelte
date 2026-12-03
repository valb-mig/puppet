<script lang="ts">
  let {
    open = $bindable(),
    title,
    text,
    action,
    busy,
    error,
    onconfirm,
  }: {
    open: boolean
    title: string
    text: string
    action: string
    busy: boolean
    error: string
    onconfirm: () => void
  } = $props()

  let dialog: HTMLDialogElement

  $effect(() => {
    if (open && !dialog.open) dialog.showModal()
    if (!open && dialog.open) dialog.close()
  })
</script>

<dialog
  bind:this={dialog}
  class="glass"
  onclose={() => (open = false)}
  onclick={(event) => event.target === dialog && (open = false)}
>
  <h3>{title}</h3>
  <p>{text}</p>
  {#if error}<p class="error">{error}</p>{/if}
  <div>
    <button onclick={() => (open = false)}>Cancelar</button>
    <button class="danger" disabled={busy} onclick={onconfirm}>{busy ? 'Apagando…' : action}</button>
  </div>
</dialog>

<style>
  dialog {
    box-sizing: border-box;
    width: min(340px, calc(100vw - 48px));
    padding: 20px;
    border-radius: 22px;
    background: #161618;
    color: var(--fg);
  }

  dialog[open] {
    animation: pop 0.22s var(--ease) both;
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.55);
    backdrop-filter: blur(4px);
  }

  h3 {
    margin: 0 0 6px;
    font-size: 1.05rem;
    font-weight: 600;
  }

  p {
    margin: 0 0 18px;
    color: var(--fg-2);
    font-size: 0.92rem;
  }

  .error {
    margin-top: -8px;
    color: #ff8a8a;
  }

  div {
    display: flex;
    gap: 8px;
  }

  button {
    flex: 1;
    padding: 11px;
    border: 1px solid var(--line-2);
    border-radius: 12px;
    background: var(--surface);
    font-weight: 500;
  }

  .danger {
    border-color: rgba(255, 90, 90, 0.4);
    background: rgba(255, 70, 70, 0.18);
    color: #ff8a8a;
  }

  .danger:disabled {
    opacity: 0.6;
  }

  @keyframes pop {
    from {
      opacity: 0;
      transform: scale(0.96);
    }
  }
</style>
