document.documentElement.classList.add('js');
document.querySelectorAll('pre span').forEach((s,i)=>s.style.setProperty('--i',i));
const els=document.querySelectorAll('.reveal');
const io=new IntersectionObserver(es=>es.forEach(e=>{if(e.isIntersecting){const g=[...e.target.parentElement.children].indexOf(e.target);e.target.style.transitionDelay=(e.target.matches('article')?g*70:0)+'ms';e.target.classList.add('in');io.unobserve(e.target)}}),{threshold:.15});
els.forEach(el=>io.observe(el));
