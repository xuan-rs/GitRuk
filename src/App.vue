<script setup lang="ts"></script>

<template>
  <main class="page">
    <div class="search-wrap">
      <input
        class="search-input"
        type="text"
        placeholder="Searching repositories or code"
        aria-label="Search"
        spellcheck="false"
      />
    </div>
  </main>
</template>

<style>
*,
*::before,
*::after {
  box-sizing: border-box;
}

html,
body,
#app {
  margin: 0;
  height: 100%;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue",
    Arial, sans-serif;
  color: #1f2328;
  background: #f6f8fa;
}
</style>

<style scoped>
.page {
  min-height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
}

.search-wrap {
  width: 100%;
  display: flex;
  justify-content: center;
}

.search-input {
  width: 260px;
  max-width: 100%;
  padding: 10px 14px;
  font-size: 14px;
  line-height: 20px;
  color: #1f2328;
  background: #ffffff;
  border: 1px solid #d0d7de;
  border-radius: 6px;
  outline: none;
  transition: width 0.2s ease, border-color 0.2s ease, box-shadow 0.2s ease;
}

.search-input::placeholder {
  color: #8c959f;
}

.search-input:hover {
  border-color: #afb8c1;
}

.search-input:focus {
  width: min(560px, 100%);
  border-color: #0969da;
  box-shadow: 0 0 0 3px rgba(9, 105, 218, 0.15);
}
</style>
