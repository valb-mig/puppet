<script lang="ts">
  import { untrack } from 'svelte'
  import type { Upload } from '../api'
  import { queue } from '../outbox.svelte'
  import { load, save } from '../store'
  import Icon from '../ui/Icon.svelte'
  import { compress } from './compress'

  let { id, locked, onsent }: { id: string; locked: boolean; onsent: () => void } = $props()

  const desktop = matchMedia('(pointer: fine)').matches
  const draft = $derived(`draft:${id}`)

  let text = $state(untrack(() => load(draft, '')))
  let images = $state<Upload[]>([])
  let reading = $state(false)
  let error = $state('')
  let picker = $state<HTMLInputElement>()

  const ready = $derived(!reading && (text.trim() !== '' || images.length > 0))

  $effect(() => {
    save(draft, text)
  })

  async function attach(files: File[]) {
    const pictures = files.filter((file) => file.type.startsWith('image/'))
    if (!pictures.length) return
    reading = true
    error = ''
    try {
      images.push(...(await Promise.all(pictures.map(compress))))
    } catch {
      error = 'Não deu para ler a imagem.'
    }
    reading = false
  }

  function pick(event: Event) {
    const input = event.currentTarget as HTMLInputElement
    attach([...(input.files ?? [])])
    input.value = ''
  }

  function paste(event: ClipboardEvent) {
    const files = [...(event.clipboardData?.files ?? [])]
    if (files.some((file) => file.type.startsWith('image/'))) {
      event.preventDefault()
      attach(files)
    }
  }

  function send() {
    if (!ready) return
    queue(id, text.trim(), images)
    text = ''
    images = []
    onsent()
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
  {#if images.length || reading}
    <div class="previews">
      {#each images as image, i (i)}
        <span class="preview">
          <img src="data:{image.mime};base64,{image.data}" alt="" />
          <button onclick={() => images.splice(i, 1)} aria-label="Tirar imagem"><Icon name="close" size={12} /></button>
        </span>
      {/each}
      {#if reading}<span class="preview loading shimmer">…</span>{/if}
    </div>
  {/if}
  <form class="glass" onsubmit={(event) => (event.preventDefault(), send())}>
    <button type="button" class="attach" onclick={() => picker?.click()} aria-label="Anexar imagem">
      <Icon name="image" size={20} />
    </button>
    <input bind:this={picker} type="file" accept="image/*" multiple hidden onchange={pick} />
    <textarea
      bind:value={text}
      onkeydown={key}
      onpaste={paste}
      rows="1"
      placeholder="Pedir ao puppet…"
      enterkeyhint={desktop ? 'send' : 'enter'}
    ></textarea>
    <button class="send" disabled={!ready} aria-label="Enviar"><Icon name="send" size={18} /></button>
  </form>
{/if}

<style>
  form {
    display: flex;
    gap: 4px;
    align-items: flex-end;
    padding: 6px;
    border-radius: 26px;
  }

  textarea {
    flex: 1;
    min-height: 24px;
    max-height: 40vh;
    padding: 9px 4px;
    border: 0;
    outline: 0;
    background: none;
    line-height: 1.4;
    resize: none;
    field-sizing: content;
  }

  textarea::placeholder {
    color: var(--fg-3);
  }

  .attach {
    display: grid;
    width: 40px;
    height: 40px;
    flex-shrink: 0;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--fg-3);
  }

  .send {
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

  .send:disabled {
    opacity: 0.4;
  }

  .previews {
    display: flex;
    gap: 8px;
    margin: 0 4px 8px;
    overflow-x: auto;
  }

  .preview {
    position: relative;
    display: grid;
    width: 56px;
    height: 56px;
    flex-shrink: 0;
    place-items: center;
    border: 1px solid var(--line-2);
    border-radius: 12px;
    overflow: hidden;
  }

  .preview img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .preview button {
    position: absolute;
    top: 3px;
    right: 3px;
    display: grid;
    width: 20px;
    height: 20px;
    place-items: center;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.7);
  }

  .note {
    margin: 0 4px 8px;
    color: var(--fg-3);
    font-size: 0.85rem;
  }
</style>
