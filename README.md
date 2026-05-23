# 🇮🇳 Pizza Analysis — Malayalam

Malayalam text analysis plugin for [INFINI Pizza](https://github.com/pizza-rs/pizza).

## Pipeline

```
StandardTokenizer → IndicNormalization → MalayalamNormalization → Lowercase
    → DecimalDigit → Stop
```

> No stemmer is available for Malayalam yet — contributions welcome!

## Components

| Component | Name | Description |
|-----------|------|-------------|
| Analyzer | `malayalam` | Full Malayalam analysis pipeline |
| Filter | `malayalam_normalization` | Chillu normalization, digit → ASCII, zero-width removal |
| Filter | `malayalam_stop` | 90+ Malayalam stop words |

### Malayalam Normalization

| Input | Output | Rule |
|-------|--------|------|
| ൧൨൩ | 123 | Malayalam digits → ASCII |
| ൺ ൻ ർ ൽ ൾ | ണ് ന് ര് ല് ള് | Atomic chillu → consonant + virama |
| ZWJ/ZWNJ/ZWS | _(removed)_ | Zero-width characters |

## License

MIT
