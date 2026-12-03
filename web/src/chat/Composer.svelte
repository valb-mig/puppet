<script lang="ts">
  import { Failure, prompt } from '../api'
  import Icon from '../ui/Icon.svelte'

  let { id, locked, onsent }: { id: string; locked: boolean; onsent: () => void } = $props()

  let text = $state('')
  let sending = $state(false)
  let error = $state('')

  const desktop = matchMedia('(pointer: fine)').matches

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
      onsent()
    } catch (failure) {
      error = (failure instanceof Failure && reasons[failure.status]) || 'Não deu para enviar.'
    }
    sending = false
  }

  function key(event: KeyboardEvent) {
    const enter = event.key === 'Enter' && !event.isComposing
    if (enter && (event.metaKey || event.ctrlKey || (desktop && !event.shiftKey))) {
      event.preventDefault()
      send()
    }
  }
</script>

{#if locked}
  <p class="note">Aberta em outro lugar (terminal ou outro app). Por enquanto, só leitura.</p>
{:else}
  {#if error}<p class="note">{error}</p>{/if}
  <form class="glass" onsubmit={(event) => (event.preventDefault(), send())}>
    <textarea
      bind:value={text}
      onkeydown={key}
      rows="1"
      placeholder="Pedir ao puppet…"
      enterkeyhint={desktop ? 'send' : 'enter'}
      disabled={sending}
    ></textarea>
    <button disabled={sending || !text.trim()} aria-label="Enviar"><Icon name="send" size={18} /></button>
  </form>
{/if}

<style>
  form {
    display: flex;
    gap: 8px;
    align-items: flex-end;
    padding: 6px 6px 6px 16px;
    border-radius: 26px;
  }

  textarea {
    flex: 1;
    min-height: 24px;
    max-height: 40vh;
    padding: 9px 0;
    border: 0;
    outline: 0;
    background: none;
    font-size: 1rem;
    line-height: 1.4;
    resize: none;
    field-sizing: content;
  }

  textarea::placeholder {
    color: var(--fg-3);
  }

  button {
    display: grid;
    width: 40px;
    height: 40px;
    flex-shrink: 0;
    place-items: center;
    border: 1px solid rgba(255, 255, 255, 0.2);
    border-radius: 50%;
    background: radial-gradient(120% 120% at 30% 20%, #4a4a50, #1c1c1f 70%);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.25),
      0 4px 14px rgba(0, 0, 0, 0.5);
  }

  button:disabled {
    opacity: 0.4;
  }

  .note {
    margin: 0 4px 8px;
    color: var(--fg-3);
    font-size: 0.85rem;
  }
</style>
