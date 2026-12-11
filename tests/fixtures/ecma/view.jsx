export const View = ({name, css: style}) => <div className='view' title="a &quot;b&quot;">Hello,   {name}!  <b>Welcome</b> back.
  <style jsx>{`
    .view { color: red; }
  `}</style>
</div>

export const style = css`.view { color: red; }`
export const label = (n) => `${n} items`
