<script lang="ts">
  import { create, Failure, type Puppet } from '../api'

  let { list }: { list?: Puppet[] } = $props()

  const folders = $derived([...new Set((list ?? []).map((puppet) => puppet.cwd))])

  let cwd = $state('')
  let text = $state('')
  let sending = $state(false)
  let error = $state('')

  let filled = false

  $effect(() => {
    if (filled || !folders[0]) return
    cwd = folders[0]
    filled = true
  })

  async function start(event: SubmitEvent) {
    event.preventDefault()
    if (!cwd.trim() || !text.trim() || sending) return
    sending = true
    error = ''
    try {
      const { id } = await create(cwd.trim(), text.trim())
      location.hash = `#/${id}`
    } catch (failure) {
      error = failure instanceof Failure && failure.status === 422 ? 'Pasta não encontrada nesta máquina.' : 'Não deu para criar.'
      sending = false
    }
  }
</script>

<header>
  <a href="#/" aria-label="Voltar">‹</a>
  <strong>Novo puppet</strong>
</header>

<form onsubmit={start}>
  <label>
    Pasta
    <input bind:value={cwd} list="folders" autocapitalize="off" autocomplete="off" spellcheck="false" />
    <datalist id="folders">
      {#each folders as folder (folder)}<option value={folder}></option>{/each}
    </datalist>
  </label>
  <label>
    O que fazer
    <textarea bind:value={text} rows="5"></textarea>
  </label>
  {#if error}<p>{error}</p>{/if}
  <button disabled={sending || !cwd.trim() || !text.trim()}>{sending ? 'Criando…' : 'Criar'}</button>
</form>

<style>
  header {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 14px 16px;
    border-bottom: 1px solid var(--line);
  }

  a {
    padding: 0 8px 0 0;
    color: inherit;
    font-size: 1.75em;
    line-height: 1;
    text-decoration: none;
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 16px;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    color: var(--dim);
    font-size: 0.9em;
  }

  input,
  textarea {
    padding: 10px 12px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 1rem;
  }

  textarea {
    resize: vertical;
  }

  p {
    margin: 0;
    color: var(--dim);
  }

  button {
    padding: 12px;
    border: 0;
    border-radius: 10px;
    background: var(--fg);
    color: var(--bg);
    font: inherit;
    font-weight: 600;
  }

  button:disabled {
    opacity: 0.35;
  }
</style>
