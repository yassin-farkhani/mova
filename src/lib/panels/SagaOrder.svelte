<script lang="ts">
  // Puts the movies of a saga in the owner's order.
  import { tick } from "svelte";
  import { imageUrl } from "#lib/api/images.ts";
  import type { Movie } from "#lib/api/library.ts";
  import Icon from "#lib/components/Icon.svelte";

  let { movies, onorder }: { movies: readonly Movie[]; onorder: (keys: string[]) => void } = $props();

  let list: HTMLOListElement;

  async function move(index: number, step: 1 | -1) {
    const keys = movies.map((m) => m.key);
    const [key] = keys.splice(index, 1);
    keys.splice(index + step, 0, key);
    onorder(keys);
    await tick();
    // The focus goes along with the movie.
    const buttons = list.children[index + step].querySelectorAll<HTMLButtonElement>("button");
    const same = buttons[step === 1 ? 1 : 0];
    (same.disabled ? buttons[step === 1 ? 0 : 1] : same).focus();
  }
</script>

<ol bind:this={list}>
  {#each movies as movie, i (movie.key)}
    <li class="mv-field">
      <b>{i + 1}</b>
      <span class="thumb">{#if movie.poster}<img src={imageUrl(movie.poster)} alt="" draggable="false" />{/if}</span>
      <span class="mv-field__text">
        <span class="mv-field__value">{movie.title.value}</span>
        <span class="mv-field__from">{movie.year.value ?? "Unknown year"}</span>
      </span>
      <button class="mova-btn mova-ring" aria-label="Move {movie.title.value} up" disabled={i === 0} onclick={() => move(i, -1)}><Icon name="up" size={20} /></button>
      <button class="mova-btn mova-ring" aria-label="Move {movie.title.value} down" disabled={i === movies.length - 1} onclick={() => move(i, 1)}><Icon name="down" size={20} /></button>
    </li>
  {/each}
</ol>

<style>
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .mv-field {
    min-height: 76px;
    padding: 8px 20px;
  }
  .mv-field:focus-within {
    border-color: rgba(214, 195, 255, 0.85);
  }
  b {
    width: 26px;
    font-family: var(--font-display);
    font-size: 26px;
    font-weight: 900;
    font-style: italic;
    text-align: center;
    color: var(--rose);
  }
  .thumb {
    flex: none;
    width: 40px;
    height: 60px;
    border-radius: 8px;
    overflow: hidden;
    background: var(--solid-3);
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  button.mova-btn {
    width: 44px;
    padding: 0;
  }
</style>
