#set page(width: auto, height: auto, margin: 0pt, fill: none)

#let math-bot-label = label("_math_bot_")
#let math-ref-bot-label = label("_math_ref_bot_")

#let y-shifts = state("y-shifts", ())
#let inline-math-count = counter("inline-math-count")

#let shift-inline-math(body) = context {
  let formula-cnt = inline-math-count.get().first()
  inline-math-count.step()
  let wrapper = text.with(top-edge: "bounds", bottom-edge: "bounds")

  let content = wrapper(
    math.attach(math.limits(body.body), b: pad([#none#math-bot-label], -1em))
      + sym.wj
      + math.attach(math.limits([#none]), b: pad([#none#math-ref-bot-label], -1em))
  )

  let shift-val = calc.round(y-shifts.final().at(formula-cnt, default: 0pt) / text.size, digits: 3)

  content + link("yshift:" + str(shift-val))[#box(width: 0pt, height: 0pt)]
}

#let math-export-template(doc) = {
  doc
  context {
    let math-bots = query(math-bot-label)
    let math-ref-bots = query(math-ref-bot-label)
    if math-bots.len() == inline-math-count.get().first() {
      let new-y-shifts = math-bots
        .zip(math-ref-bots, exact: true)
        .map(pair => {
          let (math-bot, math-ref-bot) = pair
          return math-bot.location().position().y - math-ref-bot.location().position().y
        })
      y-shifts.update(old => new-y-shifts)
    }
  }
}

#show: math-export-template
