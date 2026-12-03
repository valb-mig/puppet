<script lang="ts">
  import { Failure, prompt } from '../api'

  let { id, locked }: { id: string; locked: boolean } = $props()

  let text = $state('')
  let sending = $state(false)
  let error = $state('')

  const reasons: Record<number, string> = {
    404: 'Essa conversa não existe mais.',
    409: 'Aberta em outro lugar agora.',
    503: 'O agente não está respondendo.',
  }

  async function send() {
    const message = text.trim()
    if (!message || sending) return
    sending = true
    error = ''
    try {
      await prompt(id, message)
      text = ''
    } catch (failure) {
      error = (failure instanceof Failure && reasons[failure.status]) || 'Não deu para enviar.'
    }
    sending = false
  }

  function key(event: KeyboardEvent) {
    if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) send()
  }
</script>

{#if locked}
  <p class="note">Aberta em outro lugar (terminal ou outro app). Por enquanto, só leitura.</p>
{:else}
  {#if error}<p class="note">{error}</p>{/if}
  <form onsubmit={(event) => (event.preventDefault(), send())}>
    <textarea bind:value={text} onkeydown={key} rows="1" placeholder="Mensagem" disabled={sending}></textarea>
    <button disabled={sending || !text.trim()} aria-label="Enviar">↑</button>
  </form>
{/if}

<style>
  form {
    display: flex;
    gap: 8px;
    align-items: flex-end;
  }

  textarea {
    flex: 1;
    min-height: 40px;
    max-height: 40vh;
    padding: 9px 14px;
    border: 1px solid var(--line);
    border-radius: 20px;
    background: var(--bg);
    color: inherit;
    font: inherit;
    resize: none;
    field-sizing: content;
  }

  button {
    width: 40px;
    height: 40px;
    border: 0;
    border-radius: 50%;
    background: var(--fg);
    color: var(--bg);
    font-size: 1.2em;
  }

  button:disabled {
    opacity: 0.35;
  }

  .note {
    margin: 0 0 8px;
    color: var(--dim);
    font-size: 0.85em;
  }
</style>
