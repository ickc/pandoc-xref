The display is its label's: $$a = b \label{eq:one}$$ and so is

$$\begin{equation} c = d \label{eq:two} \end{equation}$$

$$\begin{align}
a &= \begin{cases} 1 \\ 2 \end{cases} \label{eq:first} \\
b &= c \notag \\
d &= e \\[2pt]
f &= g \tag{A} \label{eq:tagged} \\
h &= i \label{eq:last} \\
\end{align}$$

[$$\begin{align} a &= b \label{eq:in} \\ c &= d \end{align}$$]{#eq:out}

$$\begin{align*} no &= number \label{eq:star} \end{align*}$$

$$\begin{gather} j \label{eq:gather} \end{gather}$$

\begin{figure} \label{fig:raw} \end{figure}

@eq:one, @eq:two, @eq:first, [@eq:tagged], [-@eq:last], @eq:in, @eq:out, @eq:star, @eq:gather, @fig:raw, \eqref{eq:last}.

In a formula: $x \overset{\eqref{eq:one}}{=} y$, $\ref{eq:last} \\ \eqref{eq:nowhere} \é$.
