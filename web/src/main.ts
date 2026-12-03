import { mount } from 'svelte'
import './app.css'
import App from './App.svelte'
import { watch } from './keyboard'

watch()
mount(App, { target: document.getElementById('app')! })
