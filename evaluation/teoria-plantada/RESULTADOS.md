# Teoría plantada — resultados

Generado por `python3 -I plantada.py 20`. No editar a mano: se regenera con ese comando y la salida es determinista.

Parámetros: 20 semillas (0 a 19), probabilidad de cada rasgo 0,25, soporte mínimo k = 2, umbral parcial θ = 0,9, premisa parcial de a lo más 2 atributos. Banco de entrenamiento: 1152 situaciones admisibles sin `q`; banco de reserva: 1024 con `q`.

Intervalos al 95 %: **Wilson** para las proporciones de corridas (una corrida por semilla) y **bootstrap percentil** de la media para las medidas continuas, remuestreando corridas (2000 réplicas, semilla 20261206). La unidad de réplica es la semilla, no la situación. Un intervalo de ancho cero indica que todas las corridas dieron lo mismo, no certeza.

## 1. Recuperación de la teoría visible (lectura exacta de la base)

Acierto y fallas de la Definición 10 sobre las situaciones admisibles sin `q`; media de las corridas.

| ruido | n | exacto | error | espurio | silencio | conflicto |
|---|---|---|---|---|---|---|
| 0 % | 10 | 0,366 [0,304; 0,428] | 0,060 [0,043; 0,075] | 0,269 [0,195; 0,351] | 0,029 [0,016; 0,046] | 0,020 [0,006; 0,036] |
| 0 % | 20 | 0,703 [0,645; 0,766] | 0,035 [0,019; 0,051] | 0,120 [0,083; 0,164] | 0,007 [0,004; 0,009] | 0,021 [0,008; 0,036] |
| 0 % | 40 | 0,853 [0,811; 0,896] | 0,023 [0,013; 0,035] | 0,112 [0,072; 0,152] | 0,000 [0,000; 0,001] | 0,023 [0,013; 0,035] |
| 0 % | 80 | 0,950 [0,927; 0,970] | 0,013 [0,006; 0,021] | 0,050 [0,030; 0,073] | 0,000 [0,000; 0,000] | 0,013 [0,006; 0,021] |
| 0 % | 160 | 0,975 [0,962; 0,986] | 0,003 [0,001; 0,006] | 0,025 [0,014; 0,038] | 0,000 [0,000; 0,000] | 0,003 [0,001; 0,006] |
| 0 % | 320 | 0,989 [0,979; 0,997] | 0,002 [0,000; 0,005] | 0,011 [0,003; 0,021] | 0,000 [0,000; 0,000] | 0,002 [0,000; 0,005] |
| 5 % | 10 | 0,385 [0,322; 0,451] | 0,048 [0,032; 0,064] | 0,237 [0,174; 0,308] | 0,028 [0,017; 0,041] | 0,011 [0,000; 0,024] |
| 5 % | 20 | 0,683 [0,625; 0,739] | 0,021 [0,010; 0,033] | 0,101 [0,064; 0,138] | 0,008 [0,005; 0,011] | 0,010 [0,003; 0,019] |
| 5 % | 40 | 0,764 [0,717; 0,810] | 0,017 [0,010; 0,026] | 0,116 [0,082; 0,151] | 0,003 [0,001; 0,004] | 0,017 [0,010; 0,026] |
| 5 % | 80 | 0,853 [0,791; 0,906] | 0,025 [0,009; 0,048] | 0,087 [0,055; 0,126] | 0,004 [0,002; 0,006] | 0,026 [0,009; 0,050] |
| 5 % | 160 | 0,903 [0,873; 0,933] | 0,004 [0,001; 0,008] | 0,027 [0,014; 0,041] | 0,006 [0,004; 0,008] | 0,004 [0,001; 0,008] |
| 5 % | 320 | 0,880 [0,842; 0,915] | 0,003 [0,001; 0,005] | 0,010 [0,005; 0,016] | 0,011 [0,008; 0,014] | 0,003 [0,001; 0,005] |

## 2. Señal del principio escondido y del control

`señal_c`: proporción de corridas con un concepto sin rasgos que contiene `c` (el principio plantado). `señal_e`: lo mismo para `e` (el control de dos razones independientes). `otras`: señales sin `c` ni `e` por corrida (falsas alarmas).

| ruido | n | señal_c | señal_e | otras |
|---|---|---|---|---|
| 0 % | 10 | 0,95 [0,76; 0,99] | 0,55 [0,34; 0,74] | 0,0 [0,0; 0,0] |
| 0 % | 20 | 1,00 [0,84; 1,00] | 0,80 [0,58; 0,92] | 0,0 [0,0; 0,0] |
| 0 % | 40 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,0 [0,0; 0,0] |
| 0 % | 80 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,0 [0,0; 0,0] |
| 0 % | 160 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,0 [0,0; 0,0] |
| 0 % | 320 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,0 [0,0; 0,0] |
| 5 % | 10 | 0,90 [0,70; 0,97] | 0,65 [0,43; 0,82] | 0,1 [0,0; 0,2] |
| 5 % | 20 | 1,00 [0,84; 1,00] | 0,85 [0,64; 0,95] | 0,2 [0,1; 0,4] |
| 5 % | 40 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,6 [0,3; 0,8] |
| 5 % | 80 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,9 [0,6; 1,3] |
| 5 % | 160 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 1,6 [1,4; 1,8] |
| 5 % | 320 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 2,0 [1,9; 2,2] |

## 3. Factorización con `h` anotado a ciegas

Proporción de corridas que cumplen cada condición de la Definición 13 (`c2` vale por construcción); `c5` es un proxy: acierto en la reserva mayor con `h` que sin `h`. `hold Γ` y `hold Γ*`: acierto en las situaciones con `q`, sin y con `h`.

| ruido | n | h⇒c | c1 | c3 | c4 | c5 | fact | hold Γ | hold Γ* |
|---|---|---|---|---|---|---|---|---|---|
| 0 % | 10 | 0,95 [0,76; 0,99] | 1,00 [0,84; 1,00] | 0,75 [0,53; 0,89] | 0,85 [0,64; 0,95] | 1,00 [0,84; 1,00] | 0,65 [0,43; 0,82] | 0,407 [0,340; 0,478] | 0,468 [0,394; 0,545] |
| 0 % | 20 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,65 [0,43; 0,82] | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,65 [0,43; 0,82] | 0,712 [0,657; 0,766] | 0,790 [0,731; 0,852] |
| 0 % | 40 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,50 [0,30; 0,70] | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,50 [0,30; 0,70] | 0,802 [0,763; 0,838] | 0,893 [0,850; 0,934] |
| 0 % | 80 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,60 [0,39; 0,78] | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,60 [0,39; 0,78] | 0,869 [0,845; 0,891] | 0,977 [0,954; 0,995] |
| 0 % | 160 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,80 [0,58; 0,92] | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,80 [0,58; 0,92] | 0,861 [0,850; 0,872] | 0,980 [0,968; 0,991] |
| 0 % | 320 | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,90 [0,70; 0,97] | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,90 [0,70; 0,97] | 0,870 [0,863; 0,876] | 0,992 [0,984; 0,998] |
| 5 % | 10 | 0,85 [0,64; 0,95] | 1,00 [0,84; 1,00] | 0,85 [0,64; 0,95] | 0,80 [0,58; 0,92] | 0,95 [0,76; 0,99] | 0,70 [0,48; 0,85] | 0,410 [0,328; 0,494] | 0,478 [0,390; 0,564] |
| 5 % | 20 | 0,90 [0,70; 0,97] | 0,95 [0,76; 0,99] | 0,75 [0,53; 0,89] | 0,90 [0,70; 0,97] | 1,00 [0,84; 1,00] | 0,70 [0,48; 0,85] | 0,657 [0,593; 0,721] | 0,749 [0,693; 0,809] |
| 5 % | 40 | 0,85 [0,64; 0,95] | 0,85 [0,64; 0,95] | 0,50 [0,30; 0,70] | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,50 [0,30; 0,70] | 0,703 [0,653; 0,755] | 0,796 [0,748; 0,845] |
| 5 % | 80 | 0,80 [0,58; 0,92] | 0,90 [0,70; 0,97] | 0,40 [0,22; 0,61] | 1,00 [0,84; 1,00] | 1,00 [0,84; 1,00] | 0,35 [0,18; 0,57] | 0,779 [0,721; 0,827] | 0,877 [0,815; 0,929] |
| 5 % | 160 | 0,55 [0,34; 0,74] | 0,95 [0,76; 0,99] | 0,75 [0,53; 0,89] | 0,75 [0,53; 0,89] | 1,00 [0,84; 1,00] | 0,45 [0,26; 0,66] | 0,797 [0,770; 0,824] | 0,904 [0,872; 0,935] |
| 5 % | 320 | 0,35 [0,18; 0,57] | 0,60 [0,39; 0,78] | 0,80 [0,58; 0,92] | 0,90 [0,70; 0,97] | 0,95 [0,76; 0,99] | 0,45 [0,26; 0,66] | 0,778 [0,743; 0,810] | 0,872 [0,828; 0,913] |

Tamaños medios, descriptivos y sin intervalo:

| ruido | n | |base| | |Γ_A| | |Γ*_A| |
|---|---|---|---|---|
| 0 % | 10 | 31,9 | 5,4 | 3,8 |
| 0 % | 20 | 46,6 | 7,1 | 4,8 |
| 0 % | 40 | 61,5 | 8,8 | 6,2 |
| 0 % | 80 | 83,4 | 8,6 | 6,1 |
| 0 % | 160 | 103,2 | 8,3 | 6,1 |
| 0 % | 320 | 118,8 | 8,2 | 6,1 |
| 5 % | 10 | 33,0 | 5,4 | 3,9 |
| 5 % | 20 | 48,4 | 7,0 | 5,1 |
| 5 % | 40 | 69,5 | 9,1 | 6,7 |
| 5 % | 80 | 96,3 | 10,6 | 8,0 |
| 5 % | 160 | 126,9 | 13,9 | 11,8 |
| 5 % | 320 | 164,3 | 18,7 | 16,1 |

## 4. Ruido 5 %: lectura exacta frente a parcial (θ = 0,9, premisa ≤ 2, `h` anotado a ciegas)

| n | conf(h⇒c) | exacta: h⇒c | exacta: acierto | exacta: reserva | parcial: h⇒c | parcial: acierto | parcial: reserva |
|---|---|---|---|---|---|---|---|
| 40 | 0,993 [0,985; 1,000] | 0,85 [0,64; 0,95] | 0,773 [0,730; 0,814] | 0,796 [0,748; 0,845] | 1,00 [0,84; 1,00] | 0,704 [0,659; 0,751] | 0,751 [0,699; 0,805] |
| 80 | 0,993 [0,986; 0,999] | 0,80 [0,58; 0,92] | 0,857 [0,796; 0,911] | 0,877 [0,815; 0,929] | 1,00 [0,84; 1,00] | 0,795 [0,748; 0,838] | 0,836 [0,783; 0,884] |
| 160 | 0,993 [0,988; 0,996] | 0,55 [0,34; 0,74] | 0,905 [0,873; 0,936] | 0,904 [0,872; 0,935] | 1,00 [0,84; 1,00] | 0,967 [0,938; 0,989] | 0,978 [0,947; 1,000] |
| 320 | 0,993 [0,990; 0,996] | 0,35 [0,18; 0,57] | 0,874 [0,834; 0,913] | 0,872 [0,828; 0,913] | 1,00 [0,84; 1,00] | 0,985 [0,957; 1,000] | 0,984 [0,956; 1,000] |

## 5. Variante con materias (M5)

Tres materias ficticias (cocina, tipografía, código) con vocabularios propios. Cada plegado induce con dos materias (160 situaciones cada una, 320 en total), traduce al vocabulario abstracto y prueba en la tercera. Un candidato a axioma debe valer en cada materia de entrenamiento por separado (premisa ≤ 2 en el vocabulario compartido, soporte ≥ 2). Lectura exacta: θ = 1; parcial: θ = 0,9.

- `recuperado`: proporción de corridas cuyo conjunto de axiomas contiene `h ⇒ c`.
- `acierto (banco)`: en las situaciones admisibles de la tercera materia reconocidas como `h` (448 de 576 por materia), proporción en que los axiomas inducidos deciden `c` sin conflicto y la verdad es `c`. Una corrida que no recupera el axioma cuenta 0.
- `acierto (observado)`: lo mismo sobre 160 situaciones observadas de la tercera materia, con el mismo ruido que el entrenamiento.
- `falso transversal`: proporción de corridas con algún axioma inducido que falla en la tercera materia (la trampa plantada es `p ⇒ g`, que vale en cocina y código y no en tipografía).
- `teoría (banco)`: proporción de situaciones de la tercera materia en que ningún axioma inducido decide algo falso ni hay conflicto.

Con `h` anotado por oráculo y sin ruido, el acierto de una corrida que recupera el axioma es 1 por construcción; lo que se mide es si se recupera desde dos materias y si los demás axiomas inducidos lo contradicen. Con ruido, el acierto observado mide además cuánto se aparta la persona del principio.

| ruido | lectura | tercera materia | corridas | recuperado | acierto (banco) | acierto (observado) | falso transversal | teoría (banco) |
|---|---|---|---|---|---|---|---|---|
| 0 % | exacta | cocina | 20 | 1,00 [0,84; 1,00] | 1,000 [1,000; 1,000] | 1,000 [1,000; 1,000] | 0,00 [0,00; 0,16] | 1,000 [1,000; 1,000] |
| 0 % | exacta | tipografía | 20 | 1,00 [0,84; 1,00] | 1,000 [1,000; 1,000] | 1,000 [1,000; 1,000] | 1,00 [0,84; 1,00] | 0,500 [0,500; 0,500] |
| 0 % | exacta | código | 20 | 1,00 [0,84; 1,00] | 1,000 [1,000; 1,000] | 1,000 [1,000; 1,000] | 0,00 [0,00; 0,16] | 1,000 [1,000; 1,000] |
| 0 % | exacta | las tres | 60 | 1,00 [0,94; 1,00] | 1,000 [1,000; 1,000] | 1,000 [1,000; 1,000] | 0,33 [0,23; 0,46] | 0,833 [0,775; 0,892] |
| 0 % | parcial | cocina | 20 | 1,00 [0,84; 1,00] | 1,000 [1,000; 1,000] | 1,000 [1,000; 1,000] | 0,00 [0,00; 0,16] | 1,000 [1,000; 1,000] |
| 0 % | parcial | tipografía | 20 | 1,00 [0,84; 1,00] | 1,000 [1,000; 1,000] | 1,000 [1,000; 1,000] | 1,00 [0,84; 1,00] | 0,500 [0,500; 0,500] |
| 0 % | parcial | código | 20 | 1,00 [0,84; 1,00] | 1,000 [1,000; 1,000] | 1,000 [1,000; 1,000] | 0,00 [0,00; 0,16] | 1,000 [1,000; 1,000] |
| 0 % | parcial | las tres | 60 | 1,00 [0,94; 1,00] | 1,000 [1,000; 1,000] | 1,000 [1,000; 1,000] | 0,33 [0,23; 0,46] | 0,833 [0,775; 0,892] |
| 5 % | exacta | cocina | 20 | 0,05 [0,01; 0,24] | 0,050 [0,000; 0,150] | 0,047 [0,000; 0,142] | 0,00 [0,00; 0,16] | 1,000 [1,000; 1,000] |
| 5 % | exacta | tipografía | 20 | 0,15 [0,05; 0,36] | 0,150 [0,000; 0,300] | 0,148 [0,000; 0,297] | 1,00 [0,84; 1,00] | 0,519 [0,506; 0,535] |
| 5 % | exacta | código | 20 | 0,15 [0,05; 0,36] | 0,150 [0,000; 0,300] | 0,148 [0,000; 0,296] | 0,00 [0,00; 0,16] | 1,000 [1,000; 1,000] |
| 5 % | exacta | las tres | 60 | 0,12 [0,06; 0,22] | 0,117 [0,033; 0,200] | 0,114 [0,033; 0,196] | 0,33 [0,23; 0,46] | 0,840 [0,781; 0,896] |
| 5 % | parcial | cocina | 20 | 1,00 [0,84; 1,00] | 1,000 [1,000; 1,000] | 0,981 [0,974; 0,987] | 0,00 [0,00; 0,16] | 1,000 [1,000; 1,000] |
| 5 % | parcial | tipografía | 20 | 1,00 [0,84; 1,00] | 1,000 [1,000; 1,000] | 0,989 [0,984; 0,994] | 1,00 [0,84; 1,00] | 0,500 [0,500; 0,500] |
| 5 % | parcial | código | 20 | 1,00 [0,84; 1,00] | 1,000 [1,000; 1,000] | 0,984 [0,976; 0,991] | 0,00 [0,00; 0,16] | 1,000 [1,000; 1,000] |
| 5 % | parcial | las tres | 60 | 1,00 [0,94; 1,00] | 1,000 [1,000; 1,000] | 0,985 [0,981; 0,988] | 0,33 [0,23; 0,46] | 0,833 [0,775; 0,892] |

## 6. Criterios de aceptación de la propuesta 16

Umbrales copiados de la propuesta, sin ajustar. «Cumple» compara la estimación puntual con el umbral, que es como están escritos los criterios; la última columna dice además si el límite inferior del intervalo al 95 % supera el umbral.

| criterio | umbral | estimación [IC95] | veredicto | límite inferior ≥ umbral |
|---|---|---|---|---|
| M6.1 Sin ruido, acierto de la teoría visible (n = 320) | ≥ 0,95 | 0,989 [0,979; 0,997] | **Cumple** | sí |
| M6.2 Ruido 5 %, la lectura parcial conserva `h ⇒ c` (n = 320) | ≥ 0,90 | 1,000 [0,839; 1,000] | **Cumple** | no |
| M6.3 Señal del principio escondido, sin ruido (n = 320) | ≥ 0,90 | 1,000 [0,839; 1,000] | **Cumple** | no |
| M6.3 Señal del principio escondido, ruido 5 % (n = 320) | ≥ 0,90 | 1,000 [0,839; 1,000] | **Cumple** | no |
| M6.3 (se informa) Señal en el control, sin ruido (n = 320) | ≥ 0,90 | 1,000 [0,839; 1,000] | **Cumple** | no |
| M6.3 (se informa) Señal en el control, ruido 5 % (n = 320) | ≥ 0,90 | 1,000 [0,839; 1,000] | **Cumple** | no |
| M5 Sin ruido, exacta: acierto en la tercera materia (3 plegados) | ≥ 0,95 | 1,000 [1,000; 1,000] | **Cumple** | sí |
| M5 Sin ruido, exacta: acierto con cocina como tercera | ≥ 0,95 | 1,000 [1,000; 1,000] | **Cumple** | sí |
| M5 Sin ruido, exacta: acierto con tipografía como tercera | ≥ 0,95 | 1,000 [1,000; 1,000] | **Cumple** | sí |
| M5 Sin ruido, exacta: acierto con código como tercera | ≥ 0,95 | 1,000 [1,000; 1,000] | **Cumple** | sí |
| M5 (se informa) Ruido 5 %, parcial: acierto en la tercera (3 plegados) | ≥ 0,95 | 1,000 [1,000; 1,000] | **Cumple** | sí |
| M5 (se informa) Ruido 5 %, exacta: acierto en la tercera (3 plegados) | ≥ 0,95 | 0,117 [0,033; 0,200] | **No cumple** | no |
