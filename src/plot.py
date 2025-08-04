import pandas as pd
import matplotlib.pyplot as plt
import numpy as np

# Carrega o CSV (ajuste o caminho se necessário)
df = pd.read_csv('benchmark_results.csv')

# Caso haja linhas duplicadas de cabeçalho no meio do arquivo (pode acontecer),
# removemos essas linhas:
df = df[df['size'] != 'size']  # remove linhas que têm 'size' na coluna size
df = df.astype({
    'size': int,
    'amplitude': int,
    'factor': float,
    'stdsort_sec': float,
    'keysort_sec': float
})

# Gráfico 1: tempo vs tamanho para cada amplitude
plt.figure(figsize=(10,6))
for amp in sorted(df['amplitude'].unique()):
    subset = df[df['amplitude'] == amp]
    plt.plot(subset['size'], subset['stdsort_sec'], label=f'StdSort Amp={amp}', linestyle='--')
    plt.plot(subset['size'], subset['keysort_sec'], label=f'KeySort Amp={amp}')
plt.xscale('log')
plt.yscale('log')
plt.xlabel('Tamanho da coleção (log scale)')
plt.ylabel('Tempo (segundos, log scale)')
plt.title('Comparação de tempo StdSort x KeySort por tamanho (fixa amplitude)')
plt.legend()
plt.grid(True, which="both", ls="--")
plt.tight_layout()
plt.show()

# Gráfico 2: tempo vs factor
plt.figure(figsize=(10,6))
plt.plot(df['factor'], df['stdsort_sec'], 'o-', label='StdSort')
plt.plot(df['factor'], df['keysort_sec'], 'o-', label='KeySort')
plt.xscale('log')
plt.yscale('log')
plt.xlabel('Factor (Tamanho / Amplitude, log scale)')
plt.ylabel('Tempo (segundos, log scale)')
plt.title('Comparação de tempo vs Factor')
plt.legend()
plt.grid(True, which="both", ls="--")
plt.tight_layout()
plt.show()
