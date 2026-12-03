<script lang="ts">
  import { create, Failure, type Puppet } from '../api'
  import { back, go } from '../route.svelte'
  import { load, save } from '../store'
  import Icon from '../ui/Icon.svelte'

  const DRAFT = 'draft:new'

  let { list }: { list?: Puppet[] } = $props()

  const folders = $derived([...new Set((list ?? []).map((puppet) => puppet.cwd))])
  const kept = load(DRAFT, { cwd: '', text: '' })

  let cwd = $state(kept.cwd)
  let text = $state(kept.text)
  let sending = $state(false)
  let error = $state('')
  let filled = kept.cwd !== ''

  $effect(() => {
    if (filled || !folders[0]) return
    cwd = folders[0]
    filled = true
  })

  $effect(() => {
    save(DRAFT, text.trim() ? { cwd, text } : undefined)
  })

  async function start(event: SubmitEvent) {
    event.preventDefault()
    if (!cwd.trim() || !text.trim() || sending) return
    sending = true
    error = ''
    try {
      const { id } = await create(cwd.trim(), text.trim())
      text = ''
      save(DRAFT, undefined)
      go(id, true)
    } catch (failure) {
      error = failure instanceof Failure && failure.status === 422 ? 'Pasta não encontrada nesta máquina.' : 'Não deu para criar.'
      sending = false
    }
  }
</script>

<header class="bar">
  <button class="back" onclick={back} aria-label="Voltar"><Icon name="back" size={20} /></button>
  <strong>Novo puppet</strong>
</header>

<form class="glass enter" onsubmit={start}>
  <label>
    <span>Pasta</span>
    <input bind:value={cwd} list="folders" autocapitalize="off" autocomplete="off" spellcheck="false" />
    <datalist id="folders">
      {#each folders as folder (folder)}<option value={folder}></option>{/each}
    </datalist>
  </label>
  <label>
    <span>O que fazer</span>
    <textarea bind:value={text} rows="5" placeholder="Descreva a tarefa…"></textarea>
  </label>
  {#if error}<p>{error}</p>{/if}
  <button disabled={sending || !cwd.trim() || !text.trim()}>
    {#if sending}<span class="shimmer">Criando…</span>{:else}Criar puppet{/if}
  </button>
</form>

<style>
  header {
    top: 0;
    display: flex;
    gap: 10px;
    align-items: center;
    padding: calc(10px + env(safe-area-inset-top)) 14px 10px 8px;
    border-bottom: 1px solid var(--line);
  }

  .back {
    display: grid;
    width: 36px;
    height: 36px;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--fg-2);
  }

  strong {
    font-weight: 550;
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 16px;
    margin: 16px;
    padding: 18px;
    border-radius: 22px;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  label span {
    color: var(--fg-3);
    font-size: 0.75rem;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  input,
  textarea {
    padding: 11px 13px;
    border: 1px solid var(--line);
    border-radius: 12px;
    outline: 0;
    background: rgba(0, 0, 0, 0.25);
    font-size: 1rem;
    transition: border-color 0.2s var(--ease);
  }

  input:focus,
  textarea:focus {
    border-color: var(--line-2);
  }

  textarea {
    resize: vertical;
  }

  p {
    margin: 0;
    color: var(--fg-2);
  }

  button {
    padding: 12px;
    border: 1px solid rgba(255, 255, 255, 0.2);
    border-radius: 14px;
    background: radial-gradient(120% 140% at 30% 0%, #4a4a50, #1c1c1f 70%);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.2);
    font-weight: 550;
  }

  button:disabled {
    opacity: 0.4;
  }
</style>
