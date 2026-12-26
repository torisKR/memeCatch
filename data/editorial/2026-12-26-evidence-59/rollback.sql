-- Undoes apply.sql: the values as they were on 2026-12-26.
update public.meme_sources set hidden_from_public = null where id in (
  '06568975-fc3c-40f3-b464-923d2ebfaa15',
  '0975385f-481e-4d05-982f-247f86d472ff',
  '0aa50100-4d60-4478-975c-da28940adc4a',
  '14abfcf3-9fca-466a-b49c-79708828d2da',
  '16fce6bb-a06a-40a9-aa64-d5f4a2cca8d3',
  '182a12ea-090f-4bfa-8964-d3fe50cc760f',
  '1a58746d-84f8-4b78-87d2-1bb0731c41fe',
  '1f57e465-1f01-4bc1-828f-00cc27d77efc',
  '261bda60-0907-4911-a440-02ec38fcc764',
  '2d55d29f-9c2f-4e82-b830-6b86de5deae4',
  '2fdde747-661c-40e6-b4b5-edfa2e8fe5d7',
  '3230a458-bb6b-4659-b77e-dcc575a57c4a',
  '3ab3e9b0-0a06-46e2-9cee-3518ed15d8fc',
  '3d408422-8ec2-4f2b-884a-723d2cf52450',
  '3d554b09-58bc-4d9b-9a88-a24999264a69',
  '3f6796f1-e4ba-437a-b088-373bd9d8d7ee',
  '46fa8f8d-7770-4c74-91a0-d422d52706e2',
  '497b7553-50c3-4f39-a4ff-fb45c342e39f',
  '54e25023-f1d8-4f3c-a05a-e0338f34be73',
  '57ee1f75-4c1a-48c9-8b8f-fa392587ee3d',
  '5917e4c2-efe0-44d2-aed4-38493a4736fb',
  '5b5e61fa-53f0-4861-956c-767f7f5b9925',
  '616c6571-e454-4dec-93c5-41a798e5aa8a',
  '753caacb-4c4b-45b5-a9ee-31491afb2fb0',
  '7c7578f6-4ffb-48ae-bee6-8981c184da46',
  '84c40f10-efdd-4940-b428-ca3299edf154',
  '8ad28413-567f-41b0-9a84-d16782167277',
  '8f0721d0-304e-4305-84e3-b044be2aa5ae',
  '96772d6e-b328-4a0f-848a-3d7144ad4fef',
  '96849ba4-bf76-4535-a32a-c3f437ebf44f',
  '9a4b1748-9611-42a3-b536-09aa49a56e38',
  'abc70de5-e7f1-4533-aed8-3c84dd3aa1eb',
  'ac3dc9e5-9cff-4355-a9be-a8608e237d6e',
  'aded3aa0-cfae-4df0-8f70-cd0f2dd7d841',
  'bc9ee00b-36bc-43a5-aa54-893d2b41322b',
  'c140581c-f281-495e-b921-f01f30560cd1',
  'caea70eb-e960-43be-92dc-37659dc2d29f',
  'ccd654dd-f283-4eb2-85df-273f3cd78db9',
  'd190d3f3-182f-4bc0-8b3e-7281b175320b',
  'd43fd08e-c7dc-40e9-9404-c0e1b45ad262',
  'd7420d16-224c-4b44-a741-3aa91aa7dff4',
  'd83f3305-443d-4f9f-b5d7-cd35573b1b34',
  'e1ce7847-4d28-4ee9-9165-396a1fbd82ca',
  'e2bbe8a2-bea1-402a-a321-9567daaf5187',
  'e5079937-6720-4cc4-9789-e2b8c91c11e2',
  'e7d384b9-de29-4ed6-bfd3-fa207b87c0af',
  'e8019a1f-9cd8-45bb-a1ad-95850fff8d2a',
  'f23a2d5d-f0a5-4fe8-a22e-d1952d24432d',
  'f47cca03-0996-470f-aec6-76b9615f7d77',
  'f4e3dfb4-648c-4a23-8cb0-461b3c8faf20',
  'f7fe1010-a65e-4ec6-8dc9-890d161cba4b');

delete from public.meme_sources s using public.memes m, (values
    ('2au7br9f', $q$https://itunes.apple.com/lookup?id=1814703545&country=br$q$),
    ('2au7br9f', $q$https://cp.news.search.daum.net/p/172535967$q$),
    ('2au7br9f', $q$http://v.daum.net/v/20251007131813448$q$),
    ('2au7br9f', $q$http://v.daum.net/v/20260624144803751$q$),
    ('3qc4nr6p', $q$https://www.youtube.com/watch?v=0E00Zuayv9Q$q$),
    ('3qc4nr6p', $q$https://www.youtube.com/watch?v=sGM1Pc1rBU0$q$),
    ('3qc4nr6p', $q$https://www.thejakartapost.com/life/2016/10/28/pen-pineapple-apple-pen-sets-world-record.html$q$),
    ('3qc4nr6p', $q$https://news.tf.co.kr/read/economy/1664857.htm$q$),
    ('3qc4nr6p', $q$https://www.youtube.com/watch?v=cArtWwOYw7k$q$),
    ('3qc4nr6p', $q$https://maily.so/trendaword/posts/l8mo5mk1z9p$q$),
    ('3qc4nr6p', $q$https://www.itmedia.co.jp/business/spv/2204/25/news193.html$q$),
    ('3t93h8ru', $q$http://v.daum.net/v/20120625071106423$q$),
    ('3t93h8ru', $q$http://v.daum.net/v/20120708223706188$q$),
    ('3t93h8ru', $q$http://v.daum.net/v/20120709090613464$q$),
    ('3t93h8ru', $q$http://v.daum.net/v/20120809070905150$q$),
    ('3t93h8ru', $q$http://v.daum.net/v/20120824124707185$q$),
    ('3t93h8ru', $q$http://v.daum.net/v/20120922173514379$q$),
    ('3t93h8ru', $q$http://v.daum.net/v/20120911105603783$q$),
    ('3t93h8ru', $q$https://v.daum.net/v/20120814105120673$q$),
    ('3zm24ew8', $q$https://weekly.khan.co.kr/article/202508141044001$q$),
    ('64u6wftq', $q$https://www.youtube.com/watch?v=Xb9Zn18NnBY$q$),
    ('64u6wftq', $q$https://v.daum.net/v/20220718144951511$q$),
    ('68jvjktr', $q$https://www.careet.net/1862$q$),
    ('68jvjktr', $q$https://www.koreajoongangdaily.com/bilingual-news/jeolmeun-hangugindeului-sae-yuhaeng-eommawa-deiteu/12739575$q$),
    ('68jvjktr', $q$https://v.daum.net/v/20251231190149895$q$),
    ('6jh86zgk', $q$http://v.daum.net/v/20070913092911941$q$),
    ('6jh86zgk', $q$http://v.daum.net/v/20071113113805740$q$),
    ('6jh86zgk', $q$http://v.daum.net/v/20071111173411715$q$),
    ('6jh86zgk', $q$http://v.daum.net/v/20071209175214441$q$),
    ('6jh86zgk', $q$http://v.daum.net/v/20071212143131655$q$),
    ('6mshw7z9', $q$https://www.youtube.com/watch?v=PnaKtFPlKoo$q$),
    ('6mshw7z9', $q$https://www.koreadaily.com/article/20261110153927560$q$),
    ('6mshw7z9', $q$https://www.insight.co.kr/news/579333$q$),
    ('6mshw7z9', $q$https://www.youtube.com/watch?v=KA_dvJyzykM$q$),
    ('6umhkq5y', $q$http://v.daum.net/v/20130421123406596$q$),
    ('6umhkq5y', $q$http://v.daum.net/v/20130331104104951$q$),
    ('6umhkq5y', $q$http://v.daum.net/v/20170218194846418$q$),
    ('6umhkq5y', $q$http://v.daum.net/v/20261207073406744$q$),
    ('6umhkq5y', $q$http://v.daum.net/v/20261207161250113$q$),
    ('6umhkq5y', $q$http://v.daum.net/v/20261206110126144$q$),
    ('793w6xjv', $q$https://www.youtube.com/watch?v=K4xLi8IF1FM$q$),
    ('793w6xjv', $q$https://www.youtube.com/watch?v=a3FgmTfvJhA$q$),
    ('793w6xjv', $q$https://realsound.jp/2023/10/post-1450175.html$q$),
    ('793w6xjv', $q$https://realsound.jp/2023/03/post-1291608.html$q$),
    ('793w6xjv', $q$https://www.oricon.co.jp/news/2265180/full/$q$),
    ('793w6xjv', $q$https://www.openads.co.kr/content/contentDetail?contsId=10179$q$),
    ('7hgpw8mh', $q$https://news.mtn.co.kr/news-detail/2026100217131965773$q$),
    ('7hgpw8mh', $q$https://m.sedaily.com/article/20101950$q$),
    ('7hgpw8mh', $q$https://www.wikitree.co.kr/articles/1157448$q$),
    ('825zwnk4', $q$http://v.daum.net/v/20261223101044066$q$),
    ('825zwnk4', $q$http://v.daum.net/v/20261211161503678$q$),
    ('825zwnk4', $q$http://v.daum.net/v/20261209103633041$q$),
    ('8kdqbymh', $q$https://www.newsis.com/view/NISX20200529_0001041536$q$),
    ('8kdqbymh', $q$https://www.korea.kr/news/policyNewsView.do?newsId=148879225$q$),
    ('8kdqbymh', $q$https://www.mcst.go.kr/kor/s_notice/press/pressView.jsp?pSeq=18503$q$),
    ('a8txvsut', $q$https://isplus.com/article/view/isp202407030065$q$),
    ('a8txvsut', $q$https://www.hankookilbo.com/news/article/A2024082111330001412$q$),
    ('a8txvsut', $q$https://v.daum.net/v/Vp09FFj43w$q$),
    ('a8txvsut', $q$https://letter.wepick.kr/post/2594$q$),
    ('a8txvsut', $q$https://www.insight.co.kr/news/476581$q$),
    ('a8txvsut', $q$https://www.mksports.co.kr/news/entertain/11154518$q$),
    ('a9zmnefq', $q$https://maily.so/trendaword/posts/wdr9l8e0rlx$q$),
    ('a9zmnefq', $q$https://www.khan.co.kr/article/202301301552001$q$),
    ('a9zmnefq', $q$https://www.mydaily.co.kr/page/view/2026100110470170706$q$),
    ('acm59har', $q$https://www.korean-culture.org/koreanet/view.do?seq=6430$q$),
    ('acm59har', $q$https://digitalchosun.dizzo.com/site/data/html_dir/2015/11/03/2015110311566.html$q$),
    ('acm59har', $q$https://news.sbs.co.kr/news/endPage.do?news_id=N1003234814$q$),
    ('acm59har', $q$https://news.nate.com/view/20240423n36042$q$),
    ('acm59har', $q$https://v.daum.net/v/d2vuh4ucbb$q$),
    ('aufsna4z', $q$https://www.etnews.com/20170812000032$q$),
    ('aufsna4z', $q$https://www.insight.co.kr/news/200275$q$),
    ('aufsna4z', $q$https://news.nate.com/view/20251016n32003$q$),
    ('bbncxqzh', $q$https://www.seoul.co.kr/news/2002/06/11/20020611003001$q$),
    ('bbncxqzh', $q$https://www.seoul.co.kr/news/2002/05/31/20020531006004$q$),
    ('bbncxqzh', $q$https://www.khan.co.kr/article/200205311813351$q$),
    ('bjj96x3t', $q$https://news.sbs.co.kr/news/endPage.do?news_id=N1003740888$q$),
    ('bjj96x3t', $q$https://news.sbs.co.kr/news/endPage.do?news_id=N1003795402$q$),
    ('bjj96x3t', $q$https://www.sportsseoul.com/news/read/656357$q$),
    ('bjj96x3t', $q$https://www.scourt.go.kr/portal/gongbo/PeoplePopupView.work?gubun=41&seqNum=1727$q$),
    ('bnhvbgk6', $q$https://www.spotvnews.co.kr/news/articleView.html?idxno=724708$q$),
    ('bnhvbgk6', $q$http://v.daum.net/v/20241123210211814$q$),
    ('c6bu6up2', $q$https://www.insight.co.kr/news/564536$q$),
    ('c6bu6up2', $q$https://www.thescoop.co.kr/news/articleView.html?idxno=312399$q$),
    ('c6bu6up2', $q$https://sports.khan.co.kr/en/article/202610012200007$q$),
    ('cg9uvyv5', $q$https://www.youtube.com/watch?v=JWZmdWP67DA$q$),
    ('cg9uvyv5', $q$https://www.koreaboo.com/stories/true-story-behind-start-korean-fire-noodles-challenge/$q$),
    ('cg9uvyv5', $q$https://sg.news.yahoo.com/very-spicy-noodles-saved-company-100006829.html$q$),
    ('cg9uvyv5', $q$https://www.segye.com/newsView/20240116515186$q$),
    ('cg9uvyv5', $q$https://v.daum.net/v/20240703095519806$q$),
    ('cg9uvyv5', $q$https://www.ddaily.co.kr/page/view/2024071615451827194$q$),
    ('chmhpbjd', $q$http://v.daum.net/v/20260719234209393$q$),
    ('chmhpbjd', $q$http://v.daum.net/v/20260709194423399$q$),
    ('dj24zx6c', $q$https://www.wikitree.co.kr/articles/1174234$q$),
    ('epzwegpc', $q$https://newneek.co/@goldenax/article/36482$q$),
    ('fedrc4zu', $q$https://www.gangnam.go.kr/gangnamlife/2025/html/vol355/sub01_08.html$q$),
    ('fedrc4zu', $q$http://v.daum.net/v/20250806105034528$q$),
    ('g2ubgtj4', $q$https://news.tf.co.kr/read/ogmeta/2372804.htm$q$),
    ('g2ubgtj4', $q$https://maily.so/trendaword/posts/8mo56yqnr9p$q$),
    ('g2ubgtj4', $q$https://sports.khan.co.kr/article/202612231157003/amp$q$),
    ('g2ubgtj4', $q$https://isplus.com/article/view/isp202612230030$q$),
    ('g9jsxkfb', $q$https://m.yes24.com/Goods/Detail/3140566$q$),
    ('g9jsxkfb', $q$https://music.bugs.co.kr/album/171081$q$),
    ('g9jsxkfb', $q$https://mobile.busan.com/view/busan/view.php?code=20151112000091$q$),
    ('g9jsxkfb', $q$https://www.topstarnews.net/news/articleView.html?idxno=16276953$q$),
    ('gq2zdefh', $q$https://www.themoscowtimes.com/2025/01/29/russian-pop-song-sigma-boy-becomes-a-viral-hit-while-sparking-controversy-a87772$q$),
    ('gq2zdefh', $q$https://meduza.io/feature/2025/02/02/rossiyskie-podrostki-vypuskayut-pesnyu-molodezh-so-vsego-mira-snimaet-pod-nee-tiktoki-deputat-evroparlamenta-i-sorok-sorokov-zapretit$q$),
    ('h49br6xs', $q$https://www.xportsnews.com/article/1053880$q$),
    ('h49br6xs', $q$https://twig24.com/news/entertainments/broadcasting/2019/07/25/20190725500031$q$),
    ('h49br6xs', $q$https://www.hankyung.com/article/2025111281417$q$),
    ('h49br6xs', $q$https://www.xportsnews.com/article/1058600$q$),
    ('h4w6zhbr', $q$https://cine21.com/news/view/?mag_id=20654$q$),
    ('h4w6zhbr', $q$https://cine21.com/news/view/?mag_id=20653$q$),
    ('h4w6zhbr', $q$https://lady.khan.co.kr/entertainment/article/3424$q$),
    ('h4w6zhbr', $q$https://www.seoul.co.kr/news/2003/08/11/20030811029001$q$),
    ('h4w6zhbr', $q$https://www.wikitree.co.kr/articles/1129237$q$),
    ('hfm8tfmd', $q$https://www.youtube.com/watch?v=UJZqS8dyUA8$q$),
    ('hfm8tfmd', $q$https://weekly.khan.co.kr/article/7744$q$),
    ('hfm8tfmd', $q$https://v.daum.net/v/20240215120215737$q$),
    ('hfm8tfmd', $q$https://v.daum.net/v/20260314225944627$q$),
    ('hfm8tfmd', $q$https://v.daum.net/v/20260617155230426$q$),
    ('jnvtdwtz', $q$https://gogumafarm.kr/%EB%82%98-%EC%99%9C-%EC%9C%A0%ED%96%89-%EB%B0%88-%EC%86%8C%EA%B0%9C%EA%B0%80-%EC%98%81%EC%9B%90%ED%95%A0-%EA%B1%B0-%EA%B0%99%EC%A7%80-2026%EB%85%84-10%EC%9B%94-%EC%B5%9C%EC%8B%A0-%EB%B0%88-%EB%AA%A8/$q$),
    ('jnvtdwtz', $q$https://www.youtube.com/watch?v=xOu2GSjabOo$q$),
    ('m8nj7cm6', $q$https://www.youtube.com/watch?v=_QrO2-ft4aw$q$),
    ('m8nj7cm6', $q$https://www.insight.co.kr/news/319564$q$),
    ('m8nj7cm6', $q$https://isplus.com/article/view/isp202611170053$q$),
    ('m9qmrhxz', $q$https://en.seoul.co.kr/news/entertainment/broadcastN/2013/09/24/20130924025002$q$),
    ('m9qmrhxz', $q$https://www.ajunews.com/view/20240216085722252$q$),
    ('m9qmrhxz', $q$https://news.tf.co.kr/read/ptoday/1737942.htm$q$),
    ('m9qmrhxz', $q$https://www.tenasia.co.kr/article/2020012292214$q$),
    ('m9qmrhxz', $q$https://m.cafe.daum.net/subdued20club/ReHf/5773954$q$),
    ('mzgvq8xt', $q$https://www.nocutnews.co.kr/news/6573783$q$),
    ('mzgvq8xt', $q$https://m.etnews.com/20160630000081$q$),
    ('mzgvq8xt', $q$https://www.koreatimes.co.kr/entertainment/k-pop/20260908/hot-at-30-how-5-teenagers-helped-build-k-pop$q$),
    ('mzgvq8xt', $q$https://www.soompi.com/article/468788wpp/h-o-ts-jang-woo-hyuk-reveals-i-designed-our-candy-costume$q$),
    ('mzgvq8xt', $q$https://www.newsis.com/view/NISX20181014_0000441909$q$),
    ('mzgvq8xt', $q$https://www.khan.co.kr/article/202601291702001/$q$),
    ('n2jxctj2', $q$https://www.seoul.co.kr/news/2002/06/16/20020616008003$q$),
    ('n2jxctj2', $q$https://www.seoul.co.kr/news/2002/07/02/20020702015003$q$),
    ('n3gkrzah', $q$https://www.youtube.com/watch?v=wTydpC3b_0c$q$),
    ('nwrkxzua', $q$https://www.newsfreezone.co.kr/news/articleView.html?idxno=724748$q$),
    ('nwrkxzua', $q$https://careet.net/2008$q$),
    ('nwrkxzua', $q$https://www.youtube.com/watch?v=_wAOimQdZxE$q$),
    ('nwrkxzua', $q$https://www.youtube.com/watch?v=-9EJSNHu9uw$q$),
    ('nwrkxzua', $q$https://www.youtube.com/watch?v=8QmJoyq8WQY$q$),
    ('py3fd5gq', $q$https://knowyourmeme.com/memes/tralalero-tralala$q$),
    ('py3fd5gq', $q$https://www.cbc.ca/1.7528294$q$),
    ('py3fd5gq', $q$https://www.dailydot.com/memes/tralalero-tralala-meme-shark/$q$),
    ('py3fd5gq', $q$https://v.daum.net/v/20250622070312096$q$),
    ('py3fd5gq', $q$https://v.daum.net/v/20250922043304290$q$),
    ('qpgnpt7m', $q$https://v.daum.net/v/20260826085243328$q$),
    ('qpgnpt7m', $q$https://v.daum.net/v/20261021143511223$q$),
    ('qwgxkeva', $q$https://www.youtube.com/watch?v=aq-kxOZBHLQ$q$),
    ('qwgxkeva', $q$https://www.youtube.com/watch?v=x0tM_ZJByYk$q$),
    ('qwgxkeva', $q$https://www.youtube.com/watch?v=Ux42Nk7BjtQ$q$),
    ('qwgxkeva', $q$https://www.youtube.com/watch?v=TFf_PIpSJpo$q$),
    ('qzn5gs9f', $q$https://www.youtube.com/watch?v=CEeI4XUeUFo$q$),
    ('qzn5gs9f', $q$https://www.wikitree.co.kr/articles/1173997$q$),
    ('qzn5gs9f', $q$https://www.koreadaily.com/article/20261110154828138$q$),
    ('qzn5gs9f', $q$https://www.etoday.co.kr/news/view/2664143$q$),
    ('qzn5gs9f', $q$https://maily.so/trendaword/posts/wdr98q59olx$q$),
    ('qzn5gs9f', $q$https://news.nate.com/view/20261118n34073$q$),
    ('ra86attn', $q$http://v.daum.net/v/20051229190614054$q$),
    ('ra86attn', $q$http://lady.khan.co.kr/khlady.html?mode=view&code=116&artid=6137$q$),
    ('ra86attn', $q$http://v.daum.net/v/20060409083015905$q$),
    ('ra86attn', $q$http://v.daum.net/v/20110621150539995$q$),
    ('ra86attn', $q$http://v.daum.net/v/20051225000611549$q$),
    ('ra86attn', $q$http://v.daum.net/v/20170520101929951$q$),
    ('ra86attn', $q$http://v.daum.net/v/20051207140615039$q$),
    ('rqjcm7af', $q$https://www.youtube.com/watch?v=VK3rqP3qZk8$q$),
    ('rqjcm7af', $q$https://m.news.nate.com/view/20261224n03735$q$),
    ('rqjcm7af', $q$https://www.youtube.com/watch?v=ERUgWMyYpcM$q$),
    ('rqjcm7af', $q$https://luckyvicky.moamoang.co.kr/trends/gotgam-challenge/$q$),
    ('rqjcm7af', $q$https://www.youtube.com/watch?v=_JfIeFfPTPI$q$),
    ('rst6agpj', $q$https://www.youtube.com/watch?v=_lF4O8-D_GA$q$),
    ('rst6agpj', $q$http://v.daum.net/v/20150308210207974$q$),
    ('rst6agpj', $q$http://v.daum.net/v/20241016164202881$q$),
    ('rst6agpj', $q$https://news.bizwatch.co.kr/article/consumer/2026/03/25/0028$q$),
    ('rst6agpj', $q$https://knnews.co.kr/news/articleView.php?idxno=314192$q$),
    ('tj5rze52', $q$https://v.daum.net/v/20261113225918072$q$),
    ('tj5rze52', $q$https://v.daum.net/v/20261114105524031$q$),
    ('tj5rze52', $q$https://v.daum.net/v/20261116110923475$q$),
    ('tj5rze52', $q$https://v.daum.net/v/20261116093840350$q$),
    ('u5w3wz3t', $q$https://www.osen.co.kr/article/G1110332720$q$),
    ('u5w3wz3t', $q$https://www.fnnews.com/news/202006281746265774$q$),
    ('u5w3wz3t', $q$https://thetvdb.com/series/running-man/episodes/5942482$q$),
    ('ujgvhuha', $q$https://www.segye.com/newsView/20261018512762$q$),
    ('ujgvhuha', $q$https://news.jkn.co.kr/post/1039975$q$),
    ('ujgvhuha', $q$https://www.newstong.co.kr/view3.aspx?seq=14759606$q$),
    ('ujgvhuha', $q$https://www.marketing-interactive.com/from-flying-mice-to-grounded-volvos-brands-react-to-tesla-s-flying-car$q$),
    ('us5jg4gj', $q$https://knowyourmeme.com/memes/tralalero-tralala$q$),
    ('us5jg4gj', $q$https://knowyourmeme.com/memes/italian-brainrot-ai-italian-animals$q$),
    ('us5jg4gj', $q$https://www.cbc.ca/1.7528294$q$),
    ('us5jg4gj', $q$https://news.nate.com/view/20250630n34273$q$),
    ('us5jg4gj', $q$https://www.hankookilbo.com/News/Read/A2025092114530005837$q$),
    ('us5jg4gj', $q$https://www.pointdaily.co.kr/news/articleView.html?idxno=252572$q$),
    ('us5jg4gj', $q$https://www.news1.kr/society/general-society/5787840$q$),
    ('us5jg4gj', $q$https://times.seoultech.ac.kr/reports?category=132&idx=22188$q$),
    ('us5jg4gj', $q$https://www.openads.co.kr/content/contentDetail?contsId=15939$q$),
    ('uvft4u9n', $q$https://www.youtube.com/watch?v=LoWCjHz5tbk$q$),
    ('uvft4u9n', $q$https://www.youtube.com/watch?v=i98ulRYb6Jg$q$),
    ('uvft4u9n', $q$https://www.inven.co.kr/board/maple/2298/230967$q$),
    ('uvft4u9n', $q$https://v.daum.net/v/20261128093132925$q$),
    ('v2kq6jp9', $q$https://www.youtube.com/watch?v=hBwaYS1qyZo$q$),
    ('v2kq6jp9', $q$https://www.iwjnews.com/news/articleView.html?idxno=42525$q$),
    ('v2kq6jp9', $q$https://www.youtube.com/shorts/tpaGXr1o9kM$q$),
    ('v2kq6jp9', $q$https://brunch.co.kr/@a627c59722bf468/9$q$),
    ('vmyzpbcj', $q$https://v.daum.net/v/20261115220922269$q$),
    ('vmyzpbcj', $q$https://v.daum.net/v/20261123081806621$q$),
    ('vmyzpbcj', $q$https://v.daum.net/v/20261204103454765$q$),
    ('wtcrevxq', $q$https://v.daum.net/v/20080427070612138$q$),
    ('wtcrevxq', $q$https://v.daum.net/v/20080630073215799$q$),
    ('wtcrevxq', $q$https://v.daum.net/v/20060928182113245$q$),
    ('wtcrevxq', $q$https://v.daum.net/v/20071015115210015$q$),
    ('wtcrevxq', $q$https://www.youtube.com/watch?v=awjiml5PLSI$q$),
    ('wtcrevxq', $q$https://v.daum.net/v/20040216103149449$q$),
    ('wtcrevxq', $q$https://v.daum.net/v/20060904143903339$q$),
    ('xawqwxax', $q$https://v.daum.net/v/ibB60aWFq4$q$),
    ('xawqwxax', $q$https://news.bizwatch.co.kr/article/consumer/2025/01/06/0012$q$),
    ('xawqwxax', $q$https://www.madtimes.co.kr/news/articleView.html?idxno=2802$q$),
    ('xawqwxax', $q$https://www.ceoscoredaily.com/page/view/2025010612002365015$q$),
    ('xawqwxax', $q$https://www.etoday.co.kr/news/view/1775732$q$),
    ('xawqwxax', $q$http://v.daum.net/v/20250310013713438$q$),
    ('xb493bq3', $q$https://gogumafarm.kr/%EB%82%98-%EC%99%9C-%EC%9C%A0%ED%96%89-%EB%B0%88-%EC%86%8C%EA%B0%9C%EA%B0%80-%EC%98%81%EC%9B%90%ED%95%A0-%EA%B1%B0-%EA%B0%99%EC%A7%80-2026%EB%85%84-10%EC%9B%94-%EC%B5%9C%EC%8B%A0-%EB%B0%88-%EB%AA%A8/$q$),
    ('xb493bq3', $q$https://www.specialtimes.co.kr/news/articleView.html?idxno=487270$q$),
    ('xb493bq3', $q$https://news.nate.com/view/20261028n19060$q$),
    ('xb493bq3', $q$https://www.youtube.com/watch?v=2gEeUfs0bQI$q$),
    ('xedax3m5', $q$https://www.newswire.co.kr/newsRead.php?no=33365$q$),
    ('xedax3m5', $q$https://www.youtube.com/watch?v=PTdZRzIXSdg$q$),
    ('xedax3m5', $q$https://www.youtube.com/watch?v=g9pRjTgl7IQ$q$),
    ('xedax3m5', $q$http://v.daum.net/v/20210720110722315$q$),
    ('xedax3m5', $q$https://v.daum.net/v/20250904153643740$q$),
    ('zcg68bbz', $q$https://www.youtube.com/watch?v=WY4ewfj90Zc$q$),
    ('zcg68bbz', $q$https://gogumafarm.kr/?p=35825$q$),
    ('zcg68bbz', $q$https://www.esquirekorea.co.kr/article/1875812$q$),
    ('zcg68bbz', $q$https://memetranslate.substack.com/p/korean-memes-im-okayding-ding-ding$q$),
    ('zsfh8dr5', $q$https://www.spotvnews.co.kr/news/articleView.html?idxno=376540$q$),
    ('zsfh8dr5', $q$https://www.imaeil.com/page/view/2004062208154137326$q$),
    ('zsfh8dr5', $q$https://www.imaeil.com/page/view/2008041907342384123$q$),
    ('zsfh8dr5', $q$https://kbmaeil.com/article/20250617500249$q$)
  ) v(short_id, url)
 where m.id = s.meme_id and m.short_id = v.short_id and s.source_url = v.url;

update public.memes set
  summary = $q$브라질 펑크 MENTE MÁ에 맞춰 시크한 표정과 슬로우모션 안무를 선보이는 글로벌 댄스 챌린지$q$,
  description = $q$2025년 발표된 브라질 펑크 MENTE MÁ의 후렴구 "바이 도마도마도마"에서 이름을 딴 댄스 챌린지다. 2025년 7월 그룹 라이즈의 원빈이 선보인 안무 영상이 중국 도우인에서 크게 히트한 뒤 한국으로 역수입됐다. 이후 백현, 스테이씨, TXT 등 다수의 아이돌이 참여하며 그해 가을 숏폼 콘텐츠를 장악했다. 원곡 가사는 다소 거친 내용이지만 한국에서는 중독적인 비트와 도마도마 발음의 재미로 소비된다.$q$,
  origin = $q$2025년 발표된 브라질 펑크 MENTE MÁ에 맞춰 라이즈 원빈이 2025년 7월 선보인 안무 영상이 중국 도우인에서 히트한 뒤 한국으로 역수입되며 확산됐다.$q$,
  usage_note = null,
  caution = null,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "야 그거 완전 도마도마 각인데?", "situation": "친구가 괜히 있어 보이는 포즈를 잡을 때"}, {"text": "이번 주말에 도마도마 챌린지 같이 찍자, 나 안무 다 외웠어", "situation": "숏폼 안무 챌린지 얘기할 때"}, {"text": "도마도마도마 이 노래 며칠째 머릿속에서 안 떠나", "situation": "노래 후렴구가 귀에 맴돌 때"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2025,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = '2au7br9f';

update public.memes set safety_reviewed_at = null where short_id = '2au7br9f';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = '2au7br9f' and t.locale in ('ja', 'zh', 'zh-tw', 'en');

update public.memes set
  summary = $q$일본 코미디언 피코타로가 만든 중독적인 짧은 노래가 전 세계와 한국에서 유행한 글로벌 밈$q$,
  description = $q$일본 코미디언 고사카 다이마오가 연기하는 가상의 가수 피코타로의 노래 'Pen-Pineapple-Apple-Pen'과 그 영상을 가리킨다. 약 45초 분량으로, 표범무늬 노란 의상을 입은 피코타로가 펜과 사과, 파인애플을 쥐고 합치는 동작을 하며 짧은 영어 구절을 반복한다. 단순한 반복 구조와 동작 덕에 따라 하기 쉬워 립싱크와 패러디 영상이 쏟아졌고, 데스노트 류크 버전이나 세서미 스트리트 엘모와 쿠키 몬스터 버전 같은 변형도 나왔다. CNN을 비롯한 일부 언론은 이를 싸이의 강남스타일에 빗대어 소개했다.$q$,
  origin = $q$고사카 다이마오가 피코타로로 2016년 8월 25일 유튜브에 영상을 올렸고, 같은 해 10월 7일 음원이 디지털 스토어로 발매됐다. 9월 27일 저스틴 비버가 '인터넷에서 가장 좋아하는 영상'이라고 트윗하고 BBC와 CNN이 보도하면서 전 세계로 퍼졌다.$q$,
  usage_note = $q$엉뚱하고 짧은 영상이나 노래를 소개할 때, 또는 서로 다른 두 가지를 합친다는 설정으로 장난칠 때 비유로 쓸 수 있다. 'PPAP'로 줄여 부르거나 물건 이름을 바꿔 넣는 패러디 형식으로 쓴다.$q$,
  caution = $q$2016년에 유행한 밈이라 지금 쓰면 한 시대 전 개그로 느껴질 수 있다. 원곡과 영상은 제작자의 저작물이므로 그대로 가져다 상업적으로 쓰면 권리 문제가 생길 수 있다. 패러디할 때도 원작의 동작을 따라 하는 수준을 넘어 무리하게 변형하면 의도가 전달되지 않을 수 있다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "I have a 치킨, I have a 맥주. 으음~ 치맥!", "situation": "회식 자리에서 장난으로"}, {"text": "이 노래는 PPAP처럼 한 번 들으면 하루 종일 머리에 박힌다 ㅋㅋ", "situation": "댓글, 영상 속 중독성 있는 노래를 두고"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2016,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = '3qc4nr6p';

update public.memes set safety_reviewed_at = null where short_id = '3qc4nr6p';

update public.memes set
  summary = $q$박성호가 분한 일본인 캐릭터로 순간 시청률 1위까지 찍은 멘붕스쿨 코너$q$,
  description = $q$2012년 개그콘서트 코너 '멘붕스쿨'에서 박성호가 분장한 캐릭터로, "선생니무상~!", "사람이 아니무니다", "엉덩이가 작고 예쁜 나 같은 여자~ 갸루상이무니다~!" 등의 유행어로 인기를 끌었다. 개그맨들 사이에서는 반응이 미지근했지만 방청객에게는 폭소를 유발하며 코너 순간 시청률 1위를 기록했고, 최전성기에는 엔딩 코너 직전에 배치될 정도였다. 다만 일본인을 희화화했다는 이유로 인종 차별 비판도 받았다.$q$,
  origin = $q$2012년 KBS 개그콘서트 '멘붕스쿨' 코너에서 등장$q$,
  usage_note = $q$인기 유행어였지만 인종 캐리커처 논란도 함께 회자되는 코너$q$,
  caution = $q$특정 국적을 희화화한 캐릭터라 인종차별 비판 맥락과 함께 소개하는 것이 안전함$q$,
  usage_context = $q${"sns": "gray", "work": "gray", "family": "gray", "friends": "green"}$q$::jsonb,
  usage_examples = null,
  year_precision = $q$unknown$q$,
  origin_year = 2012,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = '3t93h8ru';

update public.memes set safety_reviewed_at = null where short_id = '3t93h8ru';

update public.memes set
  summary = $q$핑크퐁 아기상어 체조의 글로벌 히트 밈$q$,
  description = $q$아기상어는 더핑크퐁컴퍼니가 만든 동요 '상어 가족' 영상을 가리키는 말로, 특히 아이들의 율동이 더해진 '아기상어 체조(Baby Shark Dance)' 영상이 전 세계적으로 유명하다. 2016년 6월 공개된 이 영상은 '뚜루루뚜루' 후렴구와 따라 하기 쉬운 안무로 인기를 끌었다. 2020년 11월 유튜브 조회수 1위에 올라 기네스북에 등재됐고, 2022년 1월에는 유튜브에서 처음으로 100억 뷰를 넘겼다. 한번 들으면 머릿속에서 맴도는 노래라는 뜻의 비유로도 쓰인다.$q$,
  origin = $q$원곡 영상은 2015년 처음 공개됐고, 율동 버전인 '핑크퐁 아기상어 체조'는 2016년 6월 공개됐다. 2022년 1월 13일 누적 조회수 100억 뷰를 넘었다고 제작사가 밝혔다. 원곡이 전래 동요에서 왔다는 설은 확인하지 못했다.$q$,
  usage_note = $q$귀에 계속 맴도는 노래나 반복되는 상황을 말할 때 '아기상어급 중독성'이라고 쓴다. 아이가 있는 부모 사이에서는 율동을 따라 하거나 육아 중 겪는 에피소드를 이야기할 때 자주 등장한다.$q$,
  caution = $q$영상 속 캐릭터와 음원은 핑크퐁의 저작물이므로 상업적 편집에는 허락이 필요하다. 조회수는 집계 시점마다 달라 수치를 쓸 때 날짜를 밝히는 편이 좋다. 어린이 콘텐츠라 성인용 패러디로 변형하면 부적절하다고 받아들여질 수 있다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "하루 종일 이 노래가 머릿속에서 안 떠나, 거의 아기상어급 중독성이야", "situation": "귀에 맴도는 노래를 말할 때"}, {"text": "우리 애는 아기상어 체조만 틀어주면 바로 따라 춰요 ㅋㅋ", "situation": "아이와 놀며"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2016,
  source_work_year = null,
  meme_first_seen_year = null,
  content_reviewed_at = $q$2026-11-21T00:00:00+00:00$q$
where short_id = '3zm24ew8';

update public.memes set safety_reviewed_at = null where short_id = '3zm24ew8';

update public.memes set
  summary = $q$드라마 SKY 캐슬에서 배우 염정아의 '선생님' 발음이 만든 유행어$q$,
  description = $q$JTBC 드라마 'SKY 캐슬'에서 염정아가 연기한 한서진이 입시 코디네이터 김주영(김서형)을 '선생님'이라고 부르는 발음이 '쓰앵님'처럼 들린다는 데서 나온 유행어다. 급하게 말하는 '선생님'의 어감을 흉내 내는 방식으로 쓰이며, 같은 드라마의 '아갈머리' 대사와 함께 패러디와 성대모사의 소재가 됐다. 염정아 본인은 자신이 '선생님'이라고 말한 줄 알았고, 방송 뒤 이 표현이 퍼지자 젊은 층이 쓰는 신조어인 줄 알았다고 밝혔다. 나중에야 빠르게 말하는 '선생님'이 그렇게 들린다는 걸 알게 됐다는 것이다.$q$,
  origin = $q$2018년 말 방송을 시작해 2019년 2월 1일 종영한 JTBC 'SKY 캐슬'에서 한서진이 김주영을 '선생님'이라 부르는 대사가 시청자 귀에 '쓰앵님'으로 들려 유행어가 됐다. 염정아는 2019년 2월 인터뷰에서 이 말과 '아갈머리'가 유행할 줄 몰랐다고 말했다.$q$,
  usage_note = $q$상대에게 과장되게 부탁하거나 아부하는 상황을 장난스럽게 흉내 낼 때 쓴다. '선생님'을 '쓰앵님'으로 바꿔 부르며 급하고 애절한 말투를 덧붙이면 드라마 속 장면이 연상된다.$q$,
  caution = $q$실제 선생님이나 교수를 이 말투로 부르면 놀리거나 비꼬는 것으로 들려 무례할 수 있다. 입시 경쟁을 다룬 드라마에서 나온 말이라 수험생이나 학부모가 민감한 상황에서는 농담으로 받아들여지지 않을 수 있다. 특정 배우의 발음을 조롱하는 방향으로 쓰는 것도 피하는 편이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "쓰앵님~ 필기 한 번만 보여주세요 ㅠㅠ", "situation": "대학 단톡방, 과제 노트를 빌리고 싶을 때"}, {"text": "쓰앵님… 이번 한 번만 검토 부탁드립니다 제발요", "situation": "직장 메신저, 동료에게 마감 도움을 청하며"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2018,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = '64u6wftq';

update public.memes set safety_reviewed_at = null where short_id = '64u6wftq';

update public.memes set
  summary = $q$엄마 모습 그대로 영원히 간직하고 싶다는 마음을 담은 애정 밈$q$,
  description = $q$식품을 얼려 수분을 제거해 오래 보관하는 동결건조에서 따온 표현으로, 소중한 사람을 지금 모습 그대로 오래 곁에 두고 싶다는 마음을 장난스럽게 말한다. 가장 널리 알려진 형태가 '엄마 동결건조'이며, 딸이 엄마에게 이 이미지를 보내고 엄마가 뜻을 되묻는 장면 자체가 웃음 포인트가 됐다. '엄마' 자리에 아이돌이나 다른 소중한 대상을 넣어 전성기 모습을 간직하고 싶다는 뜻으로도 쓴다. 엄마를 유난히 좋아하는 자녀를 가리키는 '엄미새'와 함께 다뤄지며, 엄마의 나이 듦을 무겁게만 받아들이고 싶지 않은 마음을 돌려 말하는 애정 표현으로 해석된다.$q$,
  origin = $q$한 트렌드 뉴스레터(2026년 2월 25일자)에 따르면 지난 9월 X의 한 이용자가 처음 쓴 표현이 천천히 퍼지다가, 설 연휴 무렵 부모님 건강을 이야기하는 게시물과 함께 널리 알려졌고 이후 인스타그램 릴스와 스레드로 번졌다. 2026년 5월 지역 일간지 기사도 SNS 중심으로 퍼진 엄마 향한 애정 밈으로 다뤘지만, 최초 게시자와 정확한 시점은 이 기사에 나오지 않는다.$q$,
  usage_note = $q$엄마나 가족에게 쑥스러운 애정을 가볍게 돌려 표현할 때 쓴다. 가족 대화방에 이미지를 보내거나 '우리 엄마 동결건조 시켜야 함'처럼 댓글을 달 수 있고, 좋아하는 사람의 지금 모습을 간직하고 싶을 때도 쓴다.$q$,
  caution = $q$부모 세대에게는 낯선 표현이라 설명 없이 보내면 당황하거나 식품을 가리키는 말로 오해할 수 있다. 나이 듦이나 건강을 떠올리게 하는 말이기도 해서, 부모님 몸이 편치 않거나 그런 이야기에 예민한 상황에서는 부적절하게 느껴질 수 있으니 분위기를 살펴 쓰는 편이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "엄마 오늘 너무 예뻐서 동결건조 시키고 싶다. 뜻은 이 모습 그대로 오래 있어 달라는 거야", "situation": "가족 단톡방, 엄마 사진을 올리며"}, {"text": "이 시절 모습 그대로 동결건조 해 주세요 제발", "situation": "SNS 댓글, 아이돌 전성기 영상 아래"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2026,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = '68jvjktr';

update public.memes set safety_reviewed_at = null where short_id = '68jvjktr';

update public.memes set
  summary = $q$쉬운 안무로 전 국민을 따라 추게 만든 2007년 후크송$q$,
  description = $q$원더걸스의 곡 'Tell Me(텔미)'의 춤을 따라 추는 UCC 열풍을 가리킨다. 박진영이 작사, 작곡과 안무를 맡은 곡으로, 2007년 가을 인터넷에는 학생, 주부, 군대, 외국인 버전과 북한 어린이 율동 화면에 음악만 입힌 영상까지 쏟아졌다. 스포츠경향은 2007년 11월 26일 보도에서 남고생과 선생님, 교통경찰, 군인 버전은 물론 디스코춤에 변형을 가미한 에어로빅, 살사, 발레 버전과 제주 방언, 수화 버전까지 나왔다고 전했다. 같은 기사는 이 열풍을 네티즌이 문화의 소비자이자 생산자인 프로슈머로 제 몫을 한 결과로 설명했다. 주간경향에 따르면 곡은 쥬크온 차트에서 3주 연속 1위를 지켰다.$q$,
  origin = $q$원더걸스 'Tell Me'는 2007년 가을 큰 인기를 얻었다. 주간경향은 2007년 11월 13일 기사에서 학생, 주부, 군대, 외국인 버전의 UCC 동영상이 확대 재생산되고 있으며 10월 28일 지상파 가요 프로그램에서 1위를 차지했다고 전했다. 스포츠경향은 2007년 11월 23일과 26일 보도에서 군인과 경찰까지 가세한 UCC 돌풍과 전국적인 텔미춤 열기를 다뤘다.$q$,
  usage_note = $q$2000년대 후반 UCC 댄스 문화나 누구나 따라 추는 쉬운 안무의 힘을 설명할 때 예로 든다. 아이돌 곡이 일반 대중의 패러디 콘텐츠로 번지는 과정을 이야기할 때 쓰기 좋다. 특정 버전 영상을 가리키기보다 '텔미 춤 열풍'이라는 현상으로 언급하는 것이 정확하다.$q$,
  caution = $q$당시 UCC에는 학생, 교사, 교통경찰, 군인 등 일반인이 등장하는 영상이 많았다. 이런 영상을 재사용하거나 특정 개인을 조롱하는 방식으로 소개하면 초상권과 명예훼손 문제가 생길 수 있다. 원곡 음원과 뮤직비디오 클립을 쓸 때는 저작권을 확인해야 한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "2007년 텔미 춤 UCC 열풍 기억나? 그때는 군인이나 선생님도 텔미 춤을 췄대ㅋㅋ", "situation": "레트로 댄스 얘기"}, {"text": "원더걸스 텔미 춤 따라 추던 시절이 제일 재밌었던 것 같아요. 누구나 쉽게 따라 할 수 있는 안무였죠.", "situation": "댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2007,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-21T03:00:00+00:00$q$
where short_id = '6jh86zgk';

update public.memes set safety_reviewed_at = null where short_id = '6jh86zgk';

update public.memes set
  summary = $q$가수 존박이 맥도날드에서 랩으로 주문한 영상이 따라 부르는 밈이 되고, 댓글 제안대로 '존박 세트' 광고까지 나온 2026년 10월 화제$q$,
  description = $q$유튜브 채널 '존이냐박이냐'에 올라온 '맥도날드에서 랩으로 주문하는 존박(with 로꼬)'에서 시작됐다. 존박과 곽진언이 래퍼 로꼬에게 힙합 몸짓과 랩을 배운 뒤 매장에서 준비한 랩으로 메뉴를 주문하는 내용으로, 묵직한 저음으로 주문 내용을 또박또박 랩하는 구간이 짧은 영상으로 퍼졌다. 한 시청자가 이 랩을 CM송으로 쓰고 빅아치 세트와 오레오 맥플러리를 묶은 '존(John)맛 세트'를 내자는 댓글을 남겼고, 한국맥도날드는 2026년 10월 28일 공식 인스타그램에 "샤라웃 투 존박. 주문하신 광고 나왔습니다"라며 존박의 랩을 쓴 광고와 '존박 세트'를 공개했다. 이투데이는 원본 영상이 10월 30일 오전 397만 회를 넘었다고, 한국경제는 11월 7일 750만 회를 돌파했다고 전했다.$q$,
  origin = $q$2026년 10월 유튜브 채널 '존이냐박이냐'의 '맥도날드에서 랩으로 주문하는 존박(with 로꼬)' 영상에서 나왔다.$q$,
  usage_note = $q$점심 메뉴를 고르거나 부탁할 때 리듬을 넣어 '랩으로 주문'하듯 말한다. 댓글 아이디어가 실제 광고가 된 사례로 '존박 세트'를 언급하기도 한다.$q$,
  caution = $q$처음부터 맥도날드 신메뉴를 알리는 협업 콘텐츠였다. 개인 영상이 우연히 광고가 된 것처럼 설명하면 사실과 다르다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "오늘 주문은 존박처럼 랩으로 받는다. 한 명씩 리듬 타.", "situation": "점심 주문을 모을 때"}, {"text": "이거 완전 존박 세트 전개네. 주문하신 광고 나왔습니다.", "situation": "댓글 제안이 실제로 반영됐을 때"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = '6mshw7z9';

update public.memes set safety_reviewed_at = null where short_id = '6mshw7z9';

update public.meme_translations t set status = 'machine' from public.memes m
 where m.id = t.meme_id and m.short_id = '6mshw7z9' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$박명수의 유년 시절을 재현한 무한도전 레전드 특집$q$,
  description = $q$'명수는 12살'은 2011년 12월 3일과 10일에 걸쳐 MBC 예능 '무한도전'이 방송한 특집이다. 친구와 추억이 없는 박명수를 위해 멤버들이 나서 30년 만의 추억 만들기에 도전하는 내용으로, 지우개 따먹기, 생일 케이크 촛불 끄기, '무궁화꽃이 피었습니다' 같은 놀이가 소개됐다. 12월 10일 방송분에서는 멤버들이 정준하의 집을 찾아 그 시절 흔치 않던 컬러 TV와 비디오에 들뜨고, 덩치가 큰 정준하 어린이가 오징어 게임에서 괴력을 발산한다고 예고됐다. 서울신문은 이 편을 어린 시절 향수를 일으키는 성장 드라마로 소개했다.$q$,
  origin = $q$2011년 12월 3일 방송분에서 '명수는 12살' 편이 소개됐고, 12월 10일 방송이 이 특집의 마지막 이야기였다. 친구와 추억이 없는 박명수를 위해 무한도전 멤버들이 어린 시절로 돌아가 추억을 만들어 주는 내용으로 꾸며졌다.$q$,
  usage_note = $q$박명수 특유의 외로웠던 어린 시절이나 순수하고 소박했던 옛 시절을 이야기할 때 쓴다. 무한도전 명장면을 회상하는 글이나 댓글에서 '명수는 12살 편'이라고 짧게 붙이면 예능 팬들끼리 바로 통하는 표현이다. 실제 개인사를 단정하는 말로 쓰기보다 방송 콘셉트를 떠올리는 말로 쓰는 편이 자연스럽다.$q$,
  caution = $q$특집은 방송으로 연출된 상황극이므로 박명수의 실제 어린 시절 사실로 단정해 옮기면 안 된다. 정준하 등 출연자의 외모나 체격을 놀리는 맥락으로 쓰면 당사자에게 불쾌감을 줄 수 있다. 방송 장면 캡처나 클립을 무단으로 다시 올리면 방송사 저작권 문제가 생길 수 있으니 출처를 밝히고 짧게 인용한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "지우개 따먹기하던 시절 생각나네요. 완전 명수는 12살 감성이에요.", "situation": "옛날 놀이 추억을 얘기할 때"}, {"text": "무도 명수는 12살 편 다시 봐도 웃기다. 무궁화꽃이 피었습니다 장면은 레전드.", "situation": "예능 명장면을 회상하는 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2011,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T15:27:07.935186+00:00$q$
where short_id = '6umhkq5y';

update public.memes set safety_reviewed_at = null where short_id = '6umhkq5y';

update public.memes set
  summary = $q$손키스·사과 포즈를 따라하는 일본발 댄스 챌린지$q$,
  description = $q$HoneyWorks의 노래 '귀여워서 미안해'(Kawaikute Gomen)에 맞춰 가사에 따라 춤을 추는 틱톡 챌린지다. 노래의 첫 버전은 2022년 8월 13일 HoneyWorks 앨범에 수록됐고, 같은 곡이 2022년 11월 21일 디지털 싱글로 정식 발매됐다. 2022년 말 틱톡에서 두 버전 모두 확산되며 커버와 춤 영상이 이어졌다. 같은 해 말에는 세븐틴, NCT, 아이브 등 K팝 아티스트들도 춤 영상을 올렸고, 2023년 3월에는 방탄소년단 지민이 이 챌린지에 참여한 사실이 보도됐다.$q$,
  origin = $q$HoneyWorks의 앨범에 수록된 곡으로, 2022년 8월 13일 가수 Capi가 부른 버전이 처음 공개됐다. 이후 2022년 11월 21일 디지털 싱글로 발매됐다. 틱톡에서 퍼진 춤 챌린지가 이 곡의 대표적인 확산 경로였다.$q$,
  usage_note = $q$가사에 맞춘 애교 섞인 춤을 따라 할 때나 귀여운 분위기의 숏폼 영상을 이야기할 때 쓴다. 제목 자체가 '귀여워서 미안하다'라는 뜻이라 장난스러운 사과나 귀여움을 과장하는 상황에 잘 맞는다. 귀여운 행동을 칭찬하는 댓글에 가볍게 붙이는 용도로 쓰기 좋다.$q$,
  caution = $q$챌린지 영상에 아이돌이나 방탄소년단 지민 등 실제 인물이 나온 경우 해당 소속사와 본인의 초상 및 저작권을 확인해야 한다. 원곡은 HoneyWorks 측 저작물이므로 음원을 무단으로 추출해 다시 올리는 것은 피해야 한다. 커버와 패러디가 많은 밈이므로 원곡 정보와 개별 영상을 구분해서 소개하는 것이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "애교 부리면서 사과하는 거 보니 귀여워서 미안해 챌린지 생각난다 ㅋㅋ", "situation": "귀여운 사과 장면을 얘기할 때"}, {"text": "귀여워서 미안해 챌린지 따라 춰봤는데 후렴 동작 타이밍이 생각보다 어렵다.", "situation": "춤 따라 하기 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2022,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-21T06:00:00+00:00$q$
where short_id = '793w6xjv';

update public.memes set safety_reviewed_at = null where short_id = '793w6xjv';

update public.memes set
  summary = $q$과일 찹쌀떡 브랜드 한정선 매장마다 긴 대기 줄이 생긴 2026년 가을 떡 디저트 유행$q$,
  description = $q$한정선은 서울 성수동에 본점을 둔 과일 찹쌀떡 브랜드 이름이자, 이 가게 앞에 늘어선 줄을 가리키는 말로 쓰인다. 팥 대신 딸기, 골드키위, 홍시 같은 과일이나 요거트를 넣은 찹쌀떡을 한 개 4000~7500원에 오프라인 매장에서만 판다. 머니투데이는 2026년 9월 15일 평일 오후 신세계백화점 강남점 매장에 50여 명이 줄을 섰다고 전했고, 이코노미스트 기자가 10월 12일 더현대 서울 매장을 찾았을 때는 207팀이 기다리고 있었다. YTN은 11월 서울역점에서 419번째 순서를 받아 2시간을 기다린 경험을 보도했다. 협업 제품인 '한정선 요거트 찹쌀떡'은 출시 첫날 10만 개가 팔렸다. 먹고 남은 포장지를 5만 원에 판다는 중고거래 글이 논란이 됐고, 집에서 라이스페이퍼로 비슷하게 만든 '짭정선'도 등장했다. 한국경제는 두쫀쿠와 말랑이·왁뿌볼에 이어 떡 디저트 웨이팅이 유행했다며 한정선을 예로 들었다.$q$,
  origin = $q$2024년 서울 성수동에 본점을 낸 과일 찹쌀떡 가게가 SNS 입소문을 탔고, 2026년 9월부터 백화점·역사 매장의 긴 대기 줄과 함께 기사에 오르내렸다.$q$,
  usage_note = $q$줄 서서 사 먹는 디저트나 떡 디저트 유행을 말할 때 쓴다. 집에서 비슷하게 만든 것은 '짭정선'이라고 부르기도 한다.$q$,
  caution = $q$실제 상호이므로 특정 매장 홍보처럼 쓰지 않는다. 2026년 10월 식약처가 GS25에서 팔린 '한정선 피스타치오 찹쌀떡' 일부 제조분을 대장균군 기준 부적합으로 회수 대상에 지정한 일이 있다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "토요일에 한정선 줄 서 볼래? 아침 일찍 가야 덜 기다린대", "situation": "주말 약속을 잡는 단톡방에서"}, {"text": "라이스페이퍼로 짭정선 만들어 봤는데 생각보다 그럴듯함", "situation": "집에서 따라 만든 사진을 올리며"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2026,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T19:04:08.984688+00:00$q$
where short_id = '7hgpw8mh';

update public.memes set safety_reviewed_at = $q$2026-12-01T19:04:08.984688+00:00$q$ where short_id = '7hgpw8mh';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = '7hgpw8mh' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$AI 보컬로 만든 머무르의 노래가 숏폼 배경음악으로 퍼져 2026년 11월 멜론 1위에 오르며 질문형 자조 밈이 된 말$q$,
  description = $q$음악 크리에이터 머무르가 2026년 6월 발표한 록 발라드 '꿈꾸던 어른이 되었나요?'의 제목이다. 어린 시절 상상한 어른의 모습과 여전히 불안과 고민을 안고 사는 지금의 자신을 견주는 가사로, 기획과 작사는 머무르가 맡고 보컬은 생성형 음악 AI 수노(Suno)로 만들었다. 9월부터 릴스·쇼츠 배경음악으로 입소문을 타 10월 15일 멜론 톱100 3위까지 올랐고, 유튜브 뮤직 한국 인기곡 차트에서는 2위를 했다. 11월 13일 오후 5시 기준으로는 리센느 'With'와 A2O LITE 'NEON'을 제치고 멜론 톱100 1위에 올랐는데, AI로 작곡과 가창을 한 곡이 이 차트 정상에 선 것은 처음으로 보도됐다. 11월 말 지상파 음악방송에서도 음원 점수만으로 1위를 하자 가수 김재중이 "실제 땀 흘려 노력한 아티스트분들이 너무 안쓰럽다"고 밝히는 등 AI 음악 논쟁으로도 번졌다. 릴스에서는 제목의 '꿈꾸던' 자리에 다른 말을 넣은 템플릿이 돌고, 제목을 질문처럼 던진 뒤 현실적인 답을 붙이는 식으로 쓴다.$q$,
  origin = $q$머무르가 2026년 6월 발표한 '꿈꾸던 어른이 되었나요?'가 숏폼 배경음악으로 퍼져 11월 13일 멜론 톱100 1위에 오른 데서 나왔다.$q$,
  usage_note = $q$지금의 처지를 스스로 놀릴 때 제목을 질문처럼 던지고 바로 현실적인 답을 붙인다. 연말 회고 글이나 출근길 푸념에 잘 어울린다.$q$,
  caution = $q$AI로 만든 곡이라 저작권 사용료 배분과 음원 차트 공정성을 두고 논쟁이 이어지고 있다. 곡을 소개할 때 사람 가수가 부른 노래처럼 적지 않는다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "꿈꾸던 어른이 되었나요? 아니요, 막차 놓친 어른이 되었습니다.", "situation": "야근하다 막차를 놓쳤을 때"}, {"text": "너는 꿈꾸던 어른 됐네. 나는 아직 꿈만 꾸는 어른.", "situation": "친구가 연말 회고 글을 올렸을 때"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2026,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = '825zwnk4';

update public.memes set safety_reviewed_at = null where short_id = '825zwnk4';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = '825zwnk4' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$한국관광공사 홍보영상 '범 내려온다' 댄스가 세계적 밈으로 확산$q$,
  description = $q$한국관광공사의 해외 홍보 영상 시리즈 'Feel the Rhythm of Korea' 가운데 2020년 서울 편에 이날치 밴드의 '범 내려온다'가 쓰이면서 크게 유행한 현상이다. 국악풍 음악에 코믹한 춤을 얹어 관광지를 보여주는 방식이 화제가 되었고, 이날치는 '조선의 아이돌'이라는 별명을 얻었으며 패러디도 이어졌다. 관광공사가 집계한 2020년 6편의 유튜브 조회수는 약 2억 8,800만 회였고 그중 2억 6천만 회 이상이 해외 조회수였다. 다만 2021년 국정감사에서는 광고비 집행이 조회수에 크게 기여했다는 비판이 나와, 흥행 규모를 해석할 때는 이 점도 함께 언급된다.$q$,
  origin = $q$한국관광공사의 'Feel the Rhythm of Korea' 캠페인 2020년 서울 편에서 이날치 밴드의 '범 내려온다'가 사용되며 유행이 시작됐다. 보도에 따르면 이 시리즈는 2년간 14편을 약 22억 6천만 원을 들여 제작했고, 유튜브 등에서의 홍보에는 약 101억 4천만 원이 쓰였다.$q$,
  usage_note = $q$한국 관광 홍보 성공 사례를 이야기할 때, 국악이나 전통 요소를 현대적으로 풀어낸 콘텐츠를 소개할 때, 흥겨운 장면에 패러디로 곁들일 때 어울린다.$q$,
  caution = $q$'전 세계가 열광한 성공'이라고만 인용하면 사실과 어긋날 수 있다. 조회수에 광고 노출이 포함되어 해외 조회수의 의미를 두고 논란이 있었으므로, 숫자를 말할 때는 출처와 집계 기준을 함께 밝히는 편이 좋다. 노래와 영상은 제작자의 저작물이라 무단 상업 활용도 삼가야 한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "범 내려온다처럼 음악이랑 춤으로 승부 보는 레퍼런스 영상 찾아보자.", "situation": "관광 마케팅 회의 메신저"}, {"text": "이날치 범 내려온다 춤 아직도 중독적이다. 이 영상 보면 서울 가고 싶어짐ㅋㅋ", "situation": "유튜브 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2020,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = '8kdqbymh';

update public.memes set safety_reviewed_at = null where short_id = '8kdqbymh';

update public.memes set
  summary = $q$2015년 발표된 곡 '티라미수 케익'에 맞춰 애니메이션 캐릭터 춤을 따라 추는 챌린지$q$,
  description = $q$인디밴드 위아더나잇의 곡 '티라미수 케익'에 맞춰, 두 팔을 머리 위로 올려 동그라미를 만들었다가 내리며 다리를 가볍게 흔드는 춤을 따라 추는 챌린지다. 만화 '헌터x헌터'의 곤이 춤추는 영상에 이 곡을 입힌 틱톡 영상에서 퍼졌고, 곡과 춤, 캐릭터가 서로 아무 상관없이 하나로 합쳐졌다는 점이 밈의 재미로 꼽힌다. 반복되는 후렴과 느긋한 분위기 덕에 중독성이 강해 아이돌과 인플루언서까지 릴스와 쇼츠로 따라 했다. 알파벳 T를 이용한 MBTI 말장난 패러디도 나왔다. 곡 이름은 '티라미수 케이크'가 맞는 표기지만 이 밈에서는 '케익'이 더 널리 쓰인다.$q$,
  origin = $q$정확한 최초 게시 시점은 확인하지 못했다. 2024년 틱톡에서 한 이용자가 곤이 춤추는 영상에 위아더나잇의 '티라미수 케익'(2015년 4월 발매)을 입혀 올린 것이 퍼진 것으로 소개된다. 춤 동작은 중국 그룹 젓가락 형제의 'Little Apple' 안무에서 왔다는 설명이 있다. 이후 더보이즈, 아이브 레이, NCT 등이 따라 하며 확산됐다.$q$,
  usage_note = $q$유행하는 짧은 춤을 가볍게 따라 하는 릴스나 쇼츠 영상, 또는 친구들과 장난스럽게 찍는 단체 촬영에 어울린다. 오래된 곡이 한순간에 다시 인기를 얻은 사례를 설명할 때도 인용된다.$q$,
  caution = $q$곡, 춤, 캐릭터의 출처가 각각 달라 하나의 공식 안무나 공식 캠페인처럼 소개하면 사실과 맞지 않는다. 광고나 상업 영상에 곡과 만화 캐릭터를 그대로 쓰면 저작권 문제가 생길 수 있으니 개인 놀이 수준을 넘길 때는 주의해야 한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "퇴근하자마자 거울 앞에서 티라미수 케익 챌린지 5번째 도전 중ㅋㅋ", "situation": "인스타그램 릴스 캡션"}, {"text": "레이도 했다는데 우리도 오늘 모이면 티라미수 케익 챌린지 찍자", "situation": "친구들과의 단톡방"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2024,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = 'a8txvsut';

update public.memes set safety_reviewed_at = null where short_id = 'a8txvsut';

update public.memes set
  summary = $q$뉴진스 데뷔곡 Hype Boy에 맞춘 릴스 댄스 챌린지$q$,
  description = $q$뉴진스의 노래 '하입보이'를 활용한 댄스 밈이다. 누군가 질문을 던지면 뜬금없이 '뉴진스의 하입보이요'라고 답하며 곡의 춤을 추는 영상이 인스타그램 릴스, 유튜브 숏츠, 틱톡 등에서 유행했고, 레이디경향은 2023년 3월 그 기세가 노래방으로도 이어진 것으로 보인다고 전했다. 금영엔터테인먼트 집계에서 '하입보이'는 아이돌 차트 1위에 올랐다. 2023년 9월에는 뉴진스가 방탄소년단 뷔와 함께한 '하입보이' 챌린지 영상을 공식 SNS에 올렸고, 인사이트는 틱톡 공식 계정에서 공개 10시간 만에 2000만 조회수를 넘겼다고 보도했다.$q$,
  origin = $q$2022년 발표된 뉴진스 '하입보이'의 안무를 응용한 챌린지다. 2023년 3월 2일 레이디경향은 인스타그램 릴스, 유튜브 숏츠, 틱톡을 중심으로 질문에 '뉴진스의 하입보이요'라고 답하며 곡의 춤을 추는 것이 유행하는 밈이 됐다고 전했다. 2022년 8월에는 댄서들이 올린 챌린지 영상이 희화화 논란으로 보도되기도 했다.$q$,
  usage_note = $q$신곡이 나왔을 때 즉흥 댄스 드립으로 가볍게 쓰는 경우가 많다. 질문 형식에 곡명으로 받아치는 구조라서 장난스러운 댓글이나 짧은 영상 자막에 어울린다. 노래방 인기곡이나 Y2K 감성 콘텐츠를 소개할 때 함께 언급하기 좋다.$q$,
  caution = $q$2022년 8월 댄서들이 신곡 안무를 희화화한 영상을 올려 희화화 논란이 일었다. 아이돌의 안무를 조롱하는 뉘앙스로 쓰지 않도록 주의해야 한다. 원곡 음원이나 뮤직비디오 장면을 무단으로 편집해 쓰면 저작권 문제가 생길 수 있다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "오늘 점심 뭐 먹지? 뉴진스의 하입보이요!", "situation": "질문 댓글에 장난으로 답할 때"}, {"text": "노래방 아이돌 차트 1위가 하입보이래, 이건 춰야지.", "situation": "노래방 인기곡 얘기가 나왔을 때"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2022,
  source_work_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-21T06:00:00+00:00$q$
where short_id = 'a9zmnefq';

update public.memes set safety_reviewed_at = null where short_id = 'a9zmnefq';

update public.memes set
  summary = $q$2000년 드라마 '가을동화'에서 원빈이 남긴 명대사$q$,
  description = $q$KBS 드라마 '가을동화'에서 재벌 2세 한태석(원빈 분)이 은서(송혜교 분)에게 사랑을 돈으로 사겠다며 내뱉는 대사에서 나온 표현이다. 극 중에서는 "사랑? 웃기지 마. 이젠 돈으로 사겠어. 얼마면 돼!"로 이어지는 격한 고백 장면이었다. 방송이 끝난 뒤에도 오래 회자되며 개그 소재와 패러디에 자주 쓰였고, 지금은 상대의 마음이나 호의를 값으로 환산하려는 태도를 과장해서 흉내 낼 때 인용한다. 기사마다 '얼마면 돼', '얼마면 되니', '얼마면 될까'처럼 표기가 조금씩 다르고, 보그 코리아의 원빈 인터뷰는 '얼마면 되는데?'로 적었다.$q$,
  origin = $q$2000년 KBS 드라마 '가을동화'에서 원빈이 연기한 한태석이 송혜교가 연기한 은서에게 하는 대사로 나왔다. 2014년과 2015년, 2016년 기사들은 이 대사를 한국 멜로 드라마의 명대사로 꼽으며 방영 후 10년 넘게 회자되었고 개그 소재로도 자주 쓰였다고 전한다. KBS가 공식 채널에 올린 영상은 이 장면을 12회로 표시한다.$q$,
  usage_note = $q$돈이나 조건으로 모든 걸 해결하려는 사람을 장난스럽게 흉내 낼 때, 또는 갖고 싶은 물건이 품절이거나 비쌀 때 과장된 재벌 연기로 던지면 어울린다. 드라마를 아는 상대와 가벼운 농담으로 주고받는 상황에 맞는다.$q$,
  caution = $q$돈으로 사람의 마음이나 관계를 사겠다는 오만한 태도가 담긴 대사라서, 실제 돈 문제나 갈등 상황에서 진지하게 던지면 상대를 모욕하는 말이 된다. 드라마 패러디라는 점이 분명한 친한 사이의 농담에서만 쓰는 것이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "그 티켓 나한테 넘겨라. 얼마면 돼? 얼마면 되는데ㅋㅋㅋ", "situation": "단톡방에서 친구가 마지막 남은 콘서트 티켓 양도를 거절할 때"}, {"text": "품절이라니... 얼마면 돼, 얼마면 되는데ㅠㅠ 리셀가라도 낸다", "situation": "SNS 댓글에서 한정판 굿즈가 품절된 사진을 보고"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2000,
  source_work_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-25T19:25:28.367001+00:00$q$
where short_id = 'acm59har';

update public.memes set safety_reviewed_at = null where short_id = 'acm59har';

update public.memes set
  summary = $q$쇼미더머니6 팀배틀에서 우원재가 초등학생 참가자에게 던진 디스 가사$q$,
  description = $q$Mnet 〈쇼미더머니6〉 팀 배틀에서 래퍼 우원재가 당시 13세 참가자 조우찬을 향해 던진 디스 가사에서 나온 표현이다. 울어도 괜찮다고 다독이는 듯하다가 어차피 산타는 없다고 덧붙여 어린 상대의 동심을 건드리는 구조라, 거친 욕설 없이도 상대를 놀리는 재치 있는 디스로 받아들여졌다. 조우찬이 곧바로 '똑바로 해 원재야'라고 맞받아 현장 분위기도 달아올랐다. 방송 직후 클립이 SNS와 온라인 커뮤니티로 빠르게 퍼졌고, 이 문구는 상대의 순진한 기대나 환상을 깨는 농담으로 인용되기도 한다.$q$,
  origin = $q$2017년 8월 11일 방송된 〈쇼미더머니6〉 7회 팀 배틀에서 우원재가 조우찬을 상대로 한 디스 랩에서 나왔다. 보도에 따르면 방송 직후 장면이 SNS와 커뮤니티로 퍼지며 누리꾼 사이에서 우원재의 명장면 중 하나로 꼽혔다. 이 배틀에서는 다이나믹 듀오 팀이 이겼고 우원재 쪽 에이솔이 탈락 후보로 지목됐다.$q$,
  usage_note = $q$친구의 순진한 기대나 환상을 장난스럽게 깨뜨릴 때, 또는 '울어도 돼'라며 놀리듯 다독이는 상황에서 어울린다. 크리스마스 시즌 단톡방 농담으로 쓰기도 좋다.$q$,
  caution = $q$원래 상대를 겨냥한 디스 가사이므로 어린아이나 진지하게 기대하고 있는 사람에게 던지면 놀림이나 상처로 읽힐 수 있다. 가까운 사이의 농담에 한정하고, 아이 앞에서 동심을 깨는 말로 쓰는 일은 피하는 편이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "선물 기대하는 거야? 울어도 돼, 산타는 없거든.", "situation": "크리스마스를 앞둔 단톡방"}, {"text": "이번 달 성과급 나올 거라고 믿는 거야? 걱정 마, 울어도 돼. 산타는 없거든.", "situation": "직장 동료와 메신저"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2017,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = 'aufsna4z';

update public.memes set safety_reviewed_at = null where short_id = 'aufsna4z';

update public.memes set
  summary = $q$2002 월드컵 16강 이탈리아전 골든골 직후 안정환의 반지 키스 세리머니$q$,
  description = $q$안정환은 2002년 6월 18일 한일 월드컵 16강 이탈리아전에서 연장 후반 헤딩 결승골을 넣었다. 이 골로 대한민국은 처음으로 8강에 올랐다. 전반에는 페널티킥을 놓치는 등 답답한 장면도 있었지만 연장에서 결승골을 터뜨렸다. 득점 뒤 그는 왼손 약지에 낀 반지에 입을 맞추고 동료들과 함께 기뻐했다. 이 반지는 결혼반지가 아니라 연애 시절 주고받은 커플링이었다고 그는 밝혔다. 이 세리머니가 크게 유행하면서 따라 하는 사람이 많았고, 그는 '반지의 제왕'이라는 별명을 얻었다.$q$,
  origin = $q$2002년 6월 18일 한국과 이탈리아의 2002 한일 월드컵 16강전에서 나온 안정환의 연장 결승골과 그 직후의 반지 키스 세리머니다. 서울신문은 연장에서 터진 헤딩 결승골로 한국이 처음 8강에 올랐다고 전했다. 허프포스트코리아는 반지에 입맞춤한 뒤 동료들과 기뻐했고, 이 장면이 큰 유행이 됐다고 보도했다.$q$,
  usage_note = $q$2002 월드컵의 명장면이나 극적인 결승골을 떠올리게 할 때 쓴다. 특히 '반지의 제왕급'처럼 세리머니를 가리키는 비유로 붙이면 자연스럽다.$q$,
  caution = $q$세리머니 속 반지는 결혼반지가 아니라 연애 시절 주고받은 커플링이었다고 안정환이 직접 밝혔으니 결혼반지로 소개하면 틀린다. 경기 사진이나 중계 영상은 저작권이 있어 함부로 옮기지 않는 것이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "이 역전골은 완전 안정환 반지 세리머니급이다", "situation": "카톡"}, {"text": "월드컵 명장면 얘기 나오면 반지 키스는 빠질 수 없지", "situation": "SNS 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2002,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-02T00:41:50.893328+00:00$q$
where short_id = 'bbncxqzh';

update public.memes set safety_reviewed_at = $q$2026-12-02T00:41:50.893328+00:00$q$ where short_id = 'bbncxqzh';

update public.memes set
  summary = $q$13대 9로 뒤진 상황에서 혼잣말로 역전 드라마를 만든 2016 리우올림픽 펜싱 명장면$q$,
  description = $q$2016 리우올림픽 펜싱 남자 에페 개인전 결승에서 박상영 선수가 경기 중 스스로에게 되뇐 말이다. 10-14로 뒤져 패색이 짙던 상황에서 '할 수 있다'를 되뇌었고, 이후 5연속 득점으로 15-14 역전 금메달을 땄다. 세계랭킹 21위였던 선수가 3위 상대를 꺾은 역전극이라 이 장면은 크게 화제가 됐다. 쉬는 시간에 눈을 감고 같은 말을 반복하는 모습은 중계 화면에 잡혔다고 전해진다. 지금은 힘든 상황에서 자신을 다독이며 버티자는 뜻으로 쓰는 말이다.$q$,
  origin = $q$2016년 8월 9일(현지 시간) 브라질 리우데자네이루 올림픽 펜싱 남자 에페 개인전 결승이다. 서울신문과 위키트리 기사, 위키백과에 따르면 상대는 헝가리의 임레 게저(세계랭킹 3위)였고 박상영은 세계랭킹 21위였다.$q$,
  usage_note = $q$위기 상황에서 스스로를 다독이며 버티는 장면을 이야기할 때 쓰거나, 역경을 뒤집은 역전극을 칭찬할 때 인용한다.$q$,
  caution = $q$2016년 실제 경기 맥락을 담은 말이므로 가벼운 상황에 과하게 쓰면 농담이 될 수 있다. 발언의 정확한 표현은 '그래 할 수 있다'와 '나는 할 수 있다'처럼 기사마다 달라, 그대로 인용할 때는 원 기사를 확인하는 편이 안전하다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "시험 망했는데 그래 할 수 있다, 할 수 있다...", "situation": "카톡"}, {"text": "10-14에서 15-14 뒤집은 박상영처럼 끝까지 가보자", "situation": "SNS 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2016,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = 'bjj96x3t';

update public.memes set safety_reviewed_at = null where short_id = 'bjj96x3t';

update public.memes set
  summary = $q$아이브 장원영의 초긍정 사고방식에서 나온 유행어$q$,
  description = $q$'원영적 사고'는 아이브 장원영처럼 어떤 상황이든 행운으로 받아들이는 초긍정적 태도를 가리키는 말이다. '럭키비키'는 행운을 뜻하는 '럭키(Lucky)'와 장원영의 영어 이름 '비키(Vicky)'를 합친 표현이다. 원하던 빵이 품절돼 기다리다 갓 나온 빵을 받게 된 일화를 장원영이 브이로그에서 행운이 따랐다고 말한 장면이 발단이 되었고, 팬들 사이에서 이 태도를 '원영적 사고'라 부르며 SNS로 퍼졌다. 안 좋은 일을 긍정적으로 돌려 말할 때 흔히 쓰인다.$q$,
  origin = $q$2023년 9월 장원영의 아이브 공식 유튜브 브이로그(스페인 빵집 일화)에서 비롯됐다는 것이 일간스포츠 보도다. 이 표현이 대중적으로 번진 것은 2024년 3월 아이브 컴백을 앞두고 한 팬이 엑스(X)에 올린 글이 화제가 되면서다. 세계일보(2024년 6월 4일)는 두 표현이 온라인에서 유행하고 있다고 전했다.$q$,
  usage_note = $q$일이 뜻대로 되지 않았을 때 억지로라도 밝게 해석해 보자는 뜻으로 가볍게 쓴다. 자기 위안이나 농담조의 긍정 표현으로 쓰는 경우가 많다.$q$,
  caution = $q$진지한 피해나 아픔이 있는 상황에 농담처럼 쓰면 상대에게 무신경하게 들릴 수 있다. 긍정 해석이 실제 문제를 가리는 자기합리화로 비칠 수 있으니 상대의 입장을 먼저 살피는 편이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "버스 놓쳤는데 덕분에 카페에서 여유 있게 쉬었다, 완전 원영적 사고지", "situation": "카톡"}, {"text": "시험은 망했지만 다음 시험 준비할 시간이 생긴 거니까 럭키비키!", "situation": "SNS 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2024,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = 'bnhvbgk6';

update public.memes set safety_reviewed_at = null where short_id = 'bnhvbgk6';

update public.memes set
  summary = $q$일본 만화가 나가노의 캐릭터 치이카와가 2026년 극장판 흥행과 함께 국내에서 얻은 큰 인기$q$,
  description = $q$'치이카와'는 일본 만화가 나가노가 그린 캐릭터이자 작품 이름으로, 일본어로 '뭔가 작고 귀여운 녀석'이라는 뜻이다. YTN에 따르면 SNS에 올라온 그림 한 장에서 출발해 2020년부터 SNS 만화로 본격 연재됐다. 하얗고 동글동글한 치이카와와 고양이를 닮은 하치와레, 토끼 우사기가 주인공이다. 겉모습은 귀엽지만 풀을 뽑아 생계를 꾸리고 시험에 떨어져 좌절하는 현실적인 이야기가 이어진다. 국내에서는 2026년 9월 30일 '극장판 치이카와: 인어 섬의 비밀'이 개봉해 10월 26일까지 226만여 명을 모았다. KBS는 11월 22일 이 작품이 올해 개봉한 애니메이션 가운데 최고 성적을 냈고 6주 연속 주말 박스오피스 1위를 지켰다고 보도했다. 예매 관객 10명 중 7명이 여성이었고 20·30대가 60%를 차지해, 공부하고 일하며 버티는 캐릭터에 공감한 성인 팬이 흥행을 이끌었다는 분석이 나왔다. 극장 3사가 서로 다른 관람 특전을 내놓으면서 특전과 굿즈를 찾는 팬덤 수요도 흥행을 거들었다.$q$,
  origin = $q$나가노가 SNS에 올린 그림에서 시작해 2020년부터 SNS 만화로 연재됐다. 국내 열풍은 2026년 9월 30일 극장판 개봉 뒤 흥행과 함께 커졌다.$q$,
  usage_note = $q$자격증 공부나 아르바이트처럼 버티는 일상을 캐릭터에 빗대거나, 극장 특전과 굿즈 이야기를 나눌 때 쓴다.$q$,
  caution = $q$일본 작가 나가노의 저작물이라 캐릭터 그림을 굿즈나 홍보물에 함부로 쓰면 저작권 문제가 생긴다. 귀여운 그림체와 달리 어둡고 위험한 장면도 나오므로 어린이에게 보여 줄 때는 내용을 먼저 확인한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "오늘은 치이카와처럼 울고 내일 다시 하자", "situation": "자격증 시험에 떨어진 친구를 위로하며"}, {"text": "주말에 치이카와 보러 갈래? 이번 주 특전 아직 남았대", "situation": "영화를 같이 보자고 할 때"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2023,
  source_work_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T19:04:08.984688+00:00$q$
where short_id = 'c6bu6up2';

update public.memes set safety_reviewed_at = $q$2026-12-01T19:04:08.984688+00:00$q$ where short_id = 'c6bu6up2';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'c6bu6up2' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$2012년 출시된 불닭볶음면을 매운맛 그대로 먹는 모습을 촬영해 올리는 유튜브 챌린지$q$,
  description = $q$2014년 유튜브 채널 '영국남자'의 조쉬가 선물받은 불닭볶음면을 먹는 영상을 올린 것을 계기로 해외 유튜버들 사이에서 'Fire Noodle Challenge'로 확산됐다. 삼양식품이 별도 마케팅 개입 없이 소비자들의 자발적 챌린지 확산에 힘입어 불닭볶음면을 'K-매운맛'의 상징으로 키운 대표 사례로 꼽힌다.$q$,
  origin = $q$2014년 유튜브 채널 '영국남자'의 불닭볶음면 시식 영상$q$,
  usage_note = $q$매운 음식 챌린지 소재로 활용, 과도한 매운맛 섭취 주의 문구를 함께 안내$q$,
  caution = $q$매운맛으로 인한 신체 반응(복통·화상감)이 있을 수 있어 무리한 섭취는 권장하지 않음$q$,
  usage_context = $q${"sns": "yellow", "work": "yellow", "family": "yellow", "friends": "green"}$q$::jsonb,
  usage_examples = null,
  year_precision = $q$unknown$q$,
  origin_year = 2014,
  source_work_year = null,
  meme_first_seen_year = null,
  content_reviewed_at = null
where short_id = 'cg9uvyv5';

update public.memes set safety_reviewed_at = null where short_id = 'cg9uvyv5';

update public.memes set
  summary = $q$공감 못하는 사람에게 'MBTI T형이냐'고 묻는 유행어$q$,
  description = $q$성격 유형 검사 MBTI에서 T는 사고형을 뜻하며, 감정보다 논리와 효율을 앞세운다고 여겨진다. '너 T야?'는 상대가 내 감정에 공감하는 대신 사실이나 해결책만 말할 때 그 점을 짚으며 장난스럽게 되묻는 말이다. 공감 못 하는 사람이라는 놀림이 담겨 있다. 손가락이나 마늘 같은 물건으로 T 모양을 만들어 보이거나 음절을 뒤집고 T로 끝나는 말을 붙이는 식으로 변형도 많다. 일상 대화와 방송에까지 퍼져 T와 F를 가르는 기준이 사실상 공감 여부로 굳어졌다는 평가도 나왔다.$q$,
  origin = $q$2023년 초 유튜브 코미디 채널 '밈고리즘'의 '폭스클럽' 시리즈 영상에서 들뜬 말을 곧이곧대로 받아들인 상대에게 "T야?"라고 되묻는 장면이 화제가 되며 퍼졌다. 이후 틱톡과 유튜브, 온라인 커뮤니티를 거쳐 일상 말투로 자리 잡았다. 영상이 올라온 정확한 시점은 매체마다 달리 전한다.$q$,
  usage_note = $q$친구가 속상한 일을 털어놓는데 해결책부터 내놓거나, 들뜬 말에 사실 관계를 따지며 찬물을 끼얹었을 때 웃으며 던지는 식으로 어울린다. 서로 MBTI 이야기를 편하게 하는 사이에서 효과가 좋다.$q$,
  caution = $q$T 유형이 공감을 못 한다는 단정이 깔려 있어서 진지한 대화나 갈등 상황에서 쓰면 상대를 비난하는 말로 들린다. 실제로 T 유형이라는 이유로 따돌림을 호소하거나 MBTI를 숨기는 사례가 보도된 만큼 놀림이 지나치지 않게 해야 한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "야, 지금 위로가 필요한 건데 해결책부터 말하냐ㅋㅋ 너 T야?", "situation": "친구 단톡방에서 시험 망쳤다는 하소연에 다른 친구가 공부법부터 말할 때"}, {"text": "비 와서 우울하다니까 우산 챙겨 다니면 된다고? 너 T야?ㅋㅋ", "situation": "직장 동료와 점심시간 잡담"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2023,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = 'chmhpbjd';

update public.memes set safety_reviewed_at = null where short_id = 'chmhpbjd';

update public.memes set
  summary = $q$1993년 개그맨 최성훈이 유행시킨 코너와 타잔송$q$,
  description = $q$1993년 MBC '오늘은 좋은 날'의 '내일은 빛나리' 코너에서 최성훈이 부른 '타잔송'이 큰 인기를 끌며 1990년대 초 코미디 유행어 문화를 상징하는 사례가 됐다.$q$,
  origin = $q$개그맨 최성훈은 1992년 11월부터 1993년 10월까지 방영된 MBC '오늘은 좋은 날'의 코너 '내일은 빛나리'에서 캐릭터 '빛나리'를 연기하며 '타잔송'을 선보였다. '10원짜리 빤스 입고 20원짜리 칼을 차고'로 시작해 등장할 때마다 금액이 올라가는 가사 구조가 초등학생들 사이에서 크게 유행했으며, 코너 후반부에는 '아주공갈 염소똥, 열두 개에 10원'이라는 변형 가사 버전도 만들어져 함께 불렸다. 이 유행으로 최성훈은 '빛나리'라는 별명을 평생 따라다니는 정체성으로 얻게 됐다.$q$,
  usage_note = $q$1990년대 초 코미디 프로그램의 대표 사례로 언급할 수 있다$q$,
  caution = null,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = null,
  year_precision = $q$unknown$q$,
  origin_year = 1993,
  source_work_year = null,
  content_reviewed_at = null
where short_id = 'dj24zx6c';

update public.memes set safety_reviewed_at = null where short_id = 'dj24zx6c';

update public.memes set
  summary = $q$라텍스 덩어리를 손으로 쥐어짜는 모습이 모짜렐라 치즈처럼 보이는 숏폼 영상 트렌드$q$,
  description = $q$'고무짜기'는 고무나무에서 채취한 라텍스 덩어리를 손으로 쥐어짜 물기를 빼는 장면을 담은 짧은 영상을 말한다. 2025년 하반기 유튜브와 인스타그램 릴스, 틱톡에서 한국 이용자들 사이에 인기를 끌었고, 모짜렐라 치즈를 연상시키는 비주얼과 소리가 힐링 ASMR처럼 소비되었다. 댓글에서 '완익', '덜익' 같은 말로 질감을 품평하는 놀이 문화가 함께 퍼진 점이 특징이다. 한국경제와 인사이트는 반복되는 짧은 장면이 '디지털 힐링'처럼 기능한다고 분석했다.$q$,
  origin = $q$한국경제는 2025년 6월 공개된 '아시아 최대 고무 농장' 영상이 190만 회를 넘겼고 2025년 10월 하순 한국에서 크게 확산되었다고 전한다. 처음 올린 계정은 확인하지 못했고, 한국 유행은 해외 영상을 한국 이용자가 소비하며 시작되었다고 소개된다.$q$,
  usage_note = $q$짧은 영상에 '오늘의 고무짜기'처럼 캡션을 달거나 완익, 덜익 같은 품평 용어를 댓글에 쓰며 즐긴다. 스트레스를 풀고 싶을 때 보는 힐링 영상이라는 의미로도 쓰인다.$q$,
  caution = $q$해외 크리에이터의 영상을 가져와 재가공하면 저작권 문제가 생길 수 있다. 유행 주기가 짧아 곧 식을 수 있으며, 고무를 늘리고 당기는 영상이 아니라 라텍스를 짜는 영상이므로 다른 '쭉 늘리기' 영상과 혼동하지 않아야 한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "오늘도 고무짜기 보고 힐링 중, 이건 완익이다", "situation": "릴스를 보다가"}, {"text": "이 고무짜기 영상 소리 때문에 계속 보게 돼", "situation": "친구에게 영상 공유"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2025,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-02T00:38:02.984283+00:00$q$
where short_id = 'epzwegpc';

update public.memes set safety_reviewed_at = null where short_id = 'epzwegpc';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'epzwegpc' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$설탕 대신 대체당을 쓴 제로슈거 음료·주류가 2022년 이후 크게 유행$q$,
  description = $q$제로슈거 열풍은 설탕 대신 대체 감미료를 넣은 음료와 주류가 건강과 맛을 함께 챙기는 '헬시플레저' 흐름을 타고 확산된 현상을 가리킨다. 롯데칠성음료가 2022년 9월 중순 내놓은 소주 '처음처럼 새로'가 대표 사례로, 과당을 빼고 칼로리를 낮춘 제품이었다. 출시 7개월 만에 누적 판매 1억 병을 넘었다는 보도가 나오자 하이트진로도 진로 제품을 제로슈거로 내놓는 등 경쟁 제품이 잇따랐다. 제품 이름과 표시 문구가 소비자에게 헷갈린다는 지적도 함께 제기됐다.$q$,
  origin = $q$2022년 9월 중순 롯데칠성음료가 과당 대신 대체 감미료를 쓴 '처음처럼 새로'를 출시하면서 제로슈거 소주가 크게 주목받았다. 2023년 1월 보도에 따르면 무가당 소주는 무학과 대선주조가 먼저 내놓았고, 2022년 제로탄산 시장도 3000억원을 넘어선 것으로 추정됐다. 2023년 5월 보도에서 '새로'는 출시 7개월 만에 누적 판매 1억 병을 기록했다.$q$,
  usage_note = $q$건강을 챙기면서도 맛을 포기하지 않으려는 소비 흐름을 이야기할 때 쓴다. 칼로리가 걱정되는 술자리에서 제로 소주 얘기를 꺼내거나, 헬시플레저 트렌드를 설명할 때 자연스럽게 인용할 수 있다. 제로 제품을 말할 때는 당류가 0이라는 뜻인지 칼로리가 낮다는 뜻인지 구분해 쓰면 오해를 줄일 수 있다.$q$,
  caution = $q$제로슈거라는 표시는 당류 함량을 정확히 뜻하지 않을 수 있어, 라벨이나 제품명만 보고 당류 함량을 단정하지 않는 편이 안전하다. 특정 회사 제품을 과장 광고라고 단정하는 표현은 사실 확인 없이 쓰지 않는다. 칼로리와 판매량 수치는 보도 시점에 따라 달라지므로 인용할 때 출처와 시점을 함께 적는다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "제로슈거 소주라고 칼로리까지 제로는 아니더라ㅋㅋ 헬시플레저도 라벨 확인이 먼저임", "situation": "카톡"}, {"text": "제로슈거 소주 열풍 보면 건강 챙기면서 즐기는 게 트렌드인 듯", "situation": "SNS 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2022,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-21T03:00:00+00:00$q$
where short_id = 'fedrc4zu';

update public.memes set safety_reviewed_at = null where short_id = 'fedrc4zu';

update public.memes set
  summary = $q$베스티의 2013년 곡 '연애의 조건'에 맞춰 이상형의 조건을 손짓으로 하나씩 짚는 2026년 숏폼 챌린지$q$,
  description = $q$걸그룹 베스티가 2013년에 발표한 '연애의 조건(Love Options)'은 많은 것을 바라지 않는다면서도 조건을 하나씩 늘어놓는 가사가 특징이다. 2026년 여름 중국 더우인에서 배우 겸 가수 쥐징이가 이 곡에 맞춘 손 안무 영상을 올린 것이 시작으로 알려졌고, 쇼츠·틱톡·릴스로 번지며 국내에서도 8월 말부터 다시 주목받았다. 9월 중순에는 유튜브 한국 일간 쇼츠 인기곡 상위권에 올랐다는 정리가 있고, 뉴스1은 베스티의 무대 이후 '연애의 조건'의 차트 순위가 급상승했다고 보도했다. 가사의 '조건'을 최애·반려견·직장 등으로 바꿔 부르는 패러디도 많다.$q$,
  origin = $q$베스티의 2013년 곡 '연애의 조건'이 2026년 여름 손 안무 숏폼으로 다시 퍼지며 역주행했다.$q$,
  usage_note = $q$후렴에 맞춰 손으로 조건을 하나씩 짚는다. 이상형 대신 여행 메이트·점심 메뉴처럼 자기 상황의 조건으로 바꿔 부르면 농담이 된다.$q$,
  caution = $q$2026년 신곡이 아니라 2013년 곡의 역주행이다. 상대에게 바라는 점을 진지하게 말하는 장면과 헷갈리면 배경음을 확인한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "내 여행 메이트의 조건은? 늦잠 좋아하고, 아침은 두 번 먹는 사람!", "situation": "친구와 여행 계획을 짤 때"}, {"text": "오늘 점심의 조건, 하나: 국물 있을 것. 둘: 줄 안 설 것.", "situation": "팀 점심 메뉴를 정할 때"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2026,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'g2ubgtj4';

update public.memes set safety_reviewed_at = null where short_id = 'g2ubgtj4';

update public.meme_translations t set status = 'machine' from public.memes m
 where m.id = t.meme_id and m.short_id = 'g2ubgtj4' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$후렴구가 이상하게 들려 별명이 붙은 SS501 히트곡$q$,
  description = $q$SS501의 「U R Man」은 2008년 11월 발매된 미니앨범의 타이틀곡으로, 멤버 세 명이 참여한 곡이다. '암욜맨'은 이 곡의 별명인데, 후렴 발음이 그렇게 들려 붙은 이름이다. 실제 제목은 U R Man이라서 '암욜맨'으로 검색했다가 결과가 이상해 당황한 사람이 많았다는 기사가 2015년에 나왔다. 한 번 들으면 후렴이 머릿속을 떠나지 않는다는 평 때문에 시험 기간에 들으면 안 되는 노래로 불렸고, 2019년 기사는 이 곡을 수능 금지곡 목록 1위에 올렸다. 그래서 노래 자체보다 중독성 있는 후렴과 별명으로 더 자주 회자된다.$q$,
  origin = $q$2008년 11월 21일 DSP미디어에서 발매한 앨범 U R Man의 타이틀곡이다. 별명 '암욜맨'은 후렴 발음에서 나왔다고 iMBC연예가 2015년에 소개했고, 위키트리는 2019년 수능 금지곡 8선에서 이 곡을 1위로 꼽았다.$q$,
  usage_note = $q$중독성 있는 후렴이 계속 맴돌 때나 수능, 시험 기간에 듣지 말아야 할 노래를 꼽을 때 쓰면 맞다. 2000년대 후반 아이돌 노래를 추억하는 대화에서도 자연스럽다.$q$,
  caution = $q$수능 금지곡은 "듣기만 하면 집중이 깨진다"는 식의 농담이지 공식 지정이 아니므로, 실제 수험생에게 일부러 틀어 주거나 놀리는 용도로 쓰면 곤란할 수 있다. 또 곡을 SS501 전체가 부른 것으로 단정하기보다 세 명이 참여한 곡이라고 적는 편이 정확하다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "시험 기간에 암욜맨 들으면 후렴이 계속 맴돌아서 공부 못 한다 ㅋㅋ", "situation": "단톡방에서 시험 기간 이야기를 하다가"}, {"text": "암욜맨은 제목이 U R Man인 줄 몰라서 검색 못 하던 시절이 있었지", "situation": "유튜브 댓글, 2008년 무대 영상 아래"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2008,
  source_work_year = null,
  content_reviewed_at = $q$2026-12-01T15:27:07.935186+00:00$q$
where short_id = 'g9jsxkfb';

update public.memes set safety_reviewed_at = null where short_id = 'g9jsxkfb';

update public.memes set
  summary = $q$러시아 아역 듀오의 신스팝 곡, '시그마남' 밈과 결합해 틱톡서 유행$q$,
  description = $q$2024년 10월 러시아의 아역 듀오 벳시(11)와 마리아 얀콥스카야(12)가 발표한 신스팝 곡 'Sigma Boy'는 중독성 있는 후렴과 '시그마남(전형적 알파·베타 유형에서 벗어난 고독하고 자기주도적인 남성상)' 밈이 결합해 2025년 초 전 세계 틱톡에서 커버·립싱크·패러디 영상이 폭발적으로 늘었다. 한국에서도 시그마남 캐릭터를 과장되게 흉내내는 밈 영상의 배경음악으로 소비됐다.$q$,
  origin = $q$작곡가 미하일 체르티셰프의 딸 벳시와 마리아 얀콥스카야가 2024년 10월 발매했고, 2025년 초 빌보드 핫 댄스/팝 송 차트에 오르며 전세계 틱톡으로 확산됐다.$q$,
  usage_note = $q$'시그마남' 캐릭터를 과장되게 패러디하는 영상의 배경음악으로 사용$q$,
  caution = $q$노래 자체는 무해하나 '시그마남' 밈이 일부 성별 고정관념·정치적 논란과 엮여 언급되기도 함$q$,
  usage_context = $q${"sns": "yellow", "work": "yellow", "family": "yellow", "friends": "green"}$q$::jsonb,
  usage_examples = null,
  year_precision = $q$year$q$,
  origin_year = 2024,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'gq2zdefh';

update public.memes set safety_reviewed_at = null where short_id = 'gq2zdefh';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'gq2zdefh' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$태도 논란에서 반전으로 이어진 '백종원의 골목식당' 포방터시장 편 홍탁집 이야기$q$,
  description = $q$2018년 SBS 〈백종원의 골목식당〉 서울 홍은동 포방터시장 편에 나온 '홍탁집'을 둘러싼 일련의 이야기를 가리킨다. 어머니가 주방을 도맡고 아들은 가게 일에 무심한 모습으로 방송에 나와 백종원에게 태도를 지적받았고, 일주일 연습 뒤 치른 시험에서 호된 질책을 받자 자리를 박차고 나갔다가 어머니의 설득으로 돌아오는 장면이 시청자의 공분을 샀다. 이후 12월 방송에서 닭곰탕 중심으로 메뉴 방향을 바꾸고, 1년 안에 나태해지면 비용의 5배를 물겠다는 각서를 쓰면서 분위기가 달라졌다. 그래서 태도 논란에서 반전으로 이어진 대표적인 자영업 솔루션 서사로 회자되며, 불성실함을 꼬집거나 변화를 응원하는 맥락에서 인용된다.$q$,
  origin = $q$2018년 11월 7일 방송된 〈백종원의 골목식당〉 포방터시장 편(아홉 번째 골목)에서 홍탁집이 처음 소개됐다. 같은 달 14일과 21일 방송에서 아들의 태도가 논란이 되어 포털 화제 키워드에 올랐고, 12월 12일 방송에서 솔루션이 마무리됐다. 2019년 보도에서는 방송 당시보다 방문객은 줄었지만 이 가게는 여전히 손님이 많다고 전했다.$q$,
  usage_note = $q$자영업이나 일터에서 불성실했던 사람이 마음을 고쳐먹고 달라지는 과정을 이야기할 때, 또는 방송 속 솔루션 서사를 소개할 때 어울린다. 실제 방송 내용을 인용하는 것이므로 확인된 사실만 말하는 편이 안전하다.$q$,
  caution = $q$'홍탁집 아들'이라는 표현은 실존 인물을 가리키는 말이라 게으르거나 무책임한 사람을 조롱하는 별명으로 쓰면 인신공격이 된다. 방송 편집이 여론을 부추겼다는 지적도 있었으므로 특정인의 사정을 단정하거나 현재 가게 상황까지 함부로 평가하지 않는 것이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "사장님이 마음 단단히 먹고 달라졌대. 완전 골목식당 홍탁집 반전이네.", "situation": "단톡방에서 지인 가게 이야기를 할 때"}, {"text": "처음엔 태도 논란이 컸는데 닭곰탕 솔루션 이후 달라진 걸 보면 홍탁집 이야기가 괜히 회자되는 게 아니다.", "situation": "SNS 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2018,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T15:27:07.935186+00:00$q$
where short_id = 'h49br6xs';

update public.memes set safety_reviewed_at = null where short_id = 'h49br6xs';

update public.memes set
  summary = $q$2003년 드라마 '다모'의 초절정 인기 대사$q$,
  description = $q$2003년 MBC 드라마 ‘다모’ 1회에서 종사관 황보윤이 채옥에게 건넨 대사로, “아프냐”는 물음에 채옥이 답하자 황보윤이 “나도 아프다”고 말하며 수하를 누이처럼 아낀다는 마음을 드러낸다. iMBC는 이 드라마가 2003년 방송 당시 수많은 ‘드라마 폐인’을 양산하며 신드롬을 일으켰다고 소개했다. 한 커뮤니티 글은 이 열풍에서 ‘다모폐인’이라는 말까지 나왔고 이 대사가 패러디될 만큼 유명하다고 적었다. 2026년 11월 6일에는 SBS 예능 ‘비서진’에서 이서진과 하지원이 이 대사를 23년 만에 재현했다.$q$,
  origin = $q$2003년 MBC 드라마 ‘다모’ 1회에서 나온 대사다. iMBC는 이 장면을 1회 대사로 소개했고, 커뮤니티 글에 따르면 채옥이 다쳐 돌아왔을 때 황보윤(이서진)이 치료하며 건넨 말이다. 2026년 11월 6일 방송된 SBS ‘비서진’ 10회의 싱가포르 뒤풀이에서 이서진과 하지원(채옥 역)이 이 대사를 재현했다.$q$,
  usage_note = $q$공감이나 위로를 장난스럽게 건넬 때 원작 대사를 인용하는 식으로 쓴다. 상대가 힘들어 보일 때 짧게 되받아치는 농담으로 적합하다. 드라마 이야기나 이서진·하지원 예능 재현 콘텐츠를 다룰 때 언급하기 좋다.$q$,
  caution = $q$드라마 장면 클립과 캡처를 무단으로 올리면 저작권 문제가 될 수 있으므로 대사 인용에 그친다. 배우의 사생활이나 예능 촬영 뒷이야기를 과장해 단정하지 않는다. 2003년 방송이라 세대에 따라 장면을 알지 못할 수 있으니 맥락 설명을 덧붙이는 것이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "많이 힘들었지... 아프냐, 나도 아프다ㅋㅋ", "situation": "카톡 대화"}, {"text": "다모 명장면 재현 봤는데 이 대사는 여전히 찡하네요", "situation": "SNS 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2003,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-21T03:00:00+00:00$q$
where short_id = 'h4w6zhbr';

update public.memes set safety_reviewed_at = null where short_id = 'h4w6zhbr';

update public.memes set
  summary = $q$드라마 파리의 연인, 박신양의 무심한 유행어$q$,
  description = $q$2004년 SBS 주말드라마 '파리의 연인'에서 박신양이 연기한 한기주가 곤경에 처한 태영을 구해 주려고 연인인 척 데려가며 건넨 대사 '애기야, 가자'를 가리킨다. 극 중 박력과 다정함이 섞인 장면 덕분에 방영 당시 큰 인기를 끌었고, 친구끼리 서로를 '애기야'라고 부르는 유행까지 낳았다. 이후 드라마 명대사를 이야기할 때 대표 사례로 자주 소환되며, 같은 드라마의 '이 안에 너 있다'와 함께 김은숙 작가 대사의 출발점으로 거론된다. 방영 당시 패러디와 개그 소재로도 널리 쓰였다.$q$,
  origin = $q$2004년 SBS 주말드라마 '파리의 연인'에서 박신양(한기주 역)이 김정은(강태영 역)에게 한 대사다. 서울신문은 방송 20회에서 나온 대사로 전했고, 그해 인터넷 투표 등에서 최고 유행어로 꼽혔다고 보도했다. 작가는 김은숙이다.$q$,
  usage_note = $q$연인이나 친구를 장난스럽게 재촉하거나 챙겨서 데려갈 때, 또는 드라마 대사를 패러디하는 분위기에서 쓴다. 중장년층에게는 향수를 부르는 대사여서 2000년대 드라마 이야기를 할 때 자주 나온다.$q$,
  caution = $q$20년 전 드라마 대사라 젊은 층은 원본 맥락을 모를 수 있고, 상대를 '애기'라고 부르는 표현이 어린아이 취급처럼 들려 불쾌할 수 있다. 드라마 장면 클립은 방송사의 저작권이 있으니 무단 편집 영상 사용에 주의해야 한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "빨리 나와~ 애기야, 가자ㅋㅋ 늦겠다", "situation": "친구를 장난스럽게 재촉할 때"}, {"text": "파리의 연인 애기야 가자 이 대사 아직도 기억나는 사람ㅋㅋ", "situation": "옛 드라마 이야기 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2004,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-21T00:00:00+00:00$q$
where short_id = 'hfm8tfmd';

update public.memes set safety_reviewed_at = null where short_id = 'hfm8tfmd';

update public.memes set
  summary = $q$드라마 '스물다섯 스물하나' 대사에 리도어의 '영원은 그렇듯'을 붙여 행복하거나 끝나지 않는 순간을 보여 주는 릴스 밈$q$,
  description = $q$tvN 드라마 '스물다섯 스물하나'에서 나희도(김태리)가 "나 왜 이 순간이 영원할 것 같지?"라고 묻자 백이진(남주혁)이 "영원할 건가 보다"라고 답하는 대사 뒤에, 밴드 리도어의 노래 '영원은 그렇듯'을 이어 붙인 릴스 형식이다. 대사는 2022년 3월 13일 방송된 10회에서 태양고 다섯 친구가 함께한 장면에 나온다. 대사 뒤에 '오 난 여름밤을~' 하는 노래 구절이 깔리면 어제 일도 오래된 추억처럼 아련해진다는 점이 인기 요인이다. 트렌드어워드에 따르면 처음에는 결혼식이나 불꽃놀이처럼 아름다운 순간을 담은 영상이 대부분이었다. 이후 시험, 야근, 출근, 취업 준비, 주식 하락장처럼 끝났으면 하는데 끝나지 않는 상황에 반어적으로 붙이는 영상이 늘었고, HS애드는 국내에서는 이쪽이 주로 만들어진다고 정리했다. '나 왜 이 야근이 영원할 것만 같지?'처럼 '순간' 자리에 힘든 일을 넣는 변형이 대표적이고, "언제까지 영원할 건데" 같은 댓글도 함께 놀이가 됐다.$q$,
  origin = $q$2022년 3월 13일 방송된 tvN '스물다섯 스물하나' 10회 대사에 리도어의 '영원은 그렇듯'을 붙인 릴스가 2026년 10월 인스타그램에서 유행했다. 처음 조합한 사람은 확인되지 않는다.$q$,
  usage_note = $q$오래 간직하고 싶은 순간을 기록할 때도, 끝나지 않는 시험 기간이나 야근을 자조할 때도 쓴다. '순간' 자리에 상황을 바꿔 넣는다.$q$,
  caution = $q$대사는 드라마 '스물다섯 스물하나', 노래는 리도어의 '영원은 그렇듯'으로 출처가 서로 다르다. 드라마 장면이나 노래를 길게 잘라 올리면 저작권 문제가 생길 수 있다.$q$,
  usage_context = $q${"sns": "green", "work": "yellow", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "나 왜 이 시험 기간이 영원할 것만 같지? 영원할 건가 보다…", "situation": "시험 기간에 SNS 캡션으로"}, {"text": "회의가 3시간째야. 나 왜 이 순간이 영원할 것 같지", "situation": "회의가 길어질 때 단톡방에서"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2026,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T19:04:08.984688+00:00$q$
where short_id = 'jnvtdwtz';

update public.memes set safety_reviewed_at = $q$2026-12-01T19:04:08.984688+00:00$q$ where short_id = 'jnvtdwtz';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'jnvtdwtz' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$2003년 일본 노래 '사쿠란보'의 후렴 안무가 2020년 국내 인터넷 방송인들 사이에서 커버댄스로 재유행$q$,
  description = $q$일본 가수 오오츠카 아이가 2003년에 낸 노래 '사쿠란보(さくらんぼ)'에 맞춰 춤을 추거나 반응하는 영상 유행을 가리킨다. 2000년대 초 블로그 배경음악으로도 쓰이며 한국에서 이미 익숙했던 곡인데, 2020년 아프리카TV 같은 인터넷 방송에서 BJ들이 노래에 맞춰 춤추는 '사쿠란보 리액션'이 퍼지면서 다시 주목받았다. 이후 가수들의 커버 영상과 틱톡 영상으로 번졌고, 2020년 12월에는 유튜브 뮤직 한국 차트 10위권에 들었다고 일본 매체가 전했다. 귀엽고 어색한 동작을 일부러 크게 따라 하는 것이 재미 포인트라, 옛날 노래를 가볍게 리메이크하는 레트로 유행의 한 예로 자주 언급된다.$q$,
  origin = $q$원곡은 2003년 발매됐다. 일본 매체는 2017년 일본 개그 콤비의 만담에 쓰인 뒤 2018년 배우 이정석의 틱톡 따라 하기, 2019년 김준수의 커버가 이어졌고 2020년 아프리카TV로 번졌다고 정리한다. 위키트리도 김준수의 커버와 일본 콘서트 무대가 입소문을 타 2020년 인터넷 방송으로 확산됐다고 전한다.$q$,
  usage_note = $q$옛날 노래를 새삼 다시 틀어 놓고 귀엽게 춤추는 영상이나 스트리머 리액션 장면을 이야기할 때 쓰면 잘 맞는다. 추억의 노래를 챌린지로 다시 즐기는 분위기를 설명할 때도 어울린다.$q$,
  caution = $q$일본 노래의 유행이라 원곡과 가사를 둘러싼 저작권이나 커버 영상의 사용 허락을 따져 보지 않고 상업적 영상에 쓰면 문제가 될 수 있다. 또 유행의 시작점이 한 사람이나 한 방송이라고 단정하면 틀리기 쉬워, 여러 경로가 겹친 유행으로 설명하는 편이 정확하다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "사쿠란보 챌린지 영상 봤어? 이 노래 싸이월드 시절 감성 그대로라 계속 돌려 본다", "situation": "단톡방에서 옛날 노래 얘기를 하다가"}, {"text": "퇴근하고 친구들이랑 사쿠란보 챌린지 도전했는데 박자가 하나도 안 맞음 ㅋㅋ", "situation": "SNS 캡션, 친구들과 춤 영상을 올리며"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2020,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = 'm8nj7cm6';

update public.memes set safety_reviewed_at = null where short_id = 'm8nj7cm6';

update public.memes set
  summary = $q$2003년 드라마 '대장금'의 어린 장금이 대사$q$,
  description = $q$2003년 방영된 MBC 드라마 '대장금' 5회에서 어린 장금이가 최고상궁의 질문에 '어찌 홍시라 생각했느냐 하시면, 그냥 홍시 맛이 나서 홍시라 생각한 것이온데'이라 답한 장면이 시청률 50%대의 인기와 함께 오랫동안 회자되는 명대사가 됐다.$q$,
  origin = $q$2003년 9월 29일 방영된 MBC 드라마 <대장금> 5회에서 나온 장면이다. 수라간 최고상궁 정상궁이 음식 재료를 알아맞히게 하자 어린 장금이가 유일하게 홍시를 맞히며 "어찌 홍시라 생각했느냐 하시면, 그냥 홍시 맛이 나서 홍시라 생각한 것이온데"이라는 대사를 남겼다. 시청률 50%대를 넘나들던 국민 드라마의 장면이었던 만큼 오랫동안 회자되며, 이유를 명확히 설명하기 어려운 직관적 판단을 가리키는 관용구처럼 인용되고 있다.$q$,
  usage_note = $q$이유를 설명하기 애매한 상황을 유머러스하게 표현할 때 대사를 패러디할 수 있다$q$,
  caution = null,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = null,
  year_precision = $q$year$q$,
  origin_year = 2003,
  source_work_year = null,
  content_reviewed_at = $q$2026-12-25T19:25:28.367001+00:00$q$
where short_id = 'm9qmrhxz';

update public.memes set safety_reviewed_at = null where short_id = 'm9qmrhxz';

update public.memes set
  summary = $q$1996년 H.O.T.의 메가 히트곡 '캔디'와 그 안무$q$,
  description = $q$1996년 발표된 H.O.T.의 '캔디'는 아이돌 그룹 최초의 메가 히트곡으로 전 세대의 사랑을 받았다. 강타의 주사춤, 장우혁의 망치춤, 문희준의 파워레인저춤 등 멤버별 시그니처 안무가 만들어지며 1세대 아이돌 팬덤 문화를 상징하는 곡이 됐다.$q$,
  origin = $q$1996년 H.O.T. 1집 후속곡으로, 원래 SM은 '캔디'를 타이틀곡으로 밀었으나 멤버들의 의견에 따라 '전사의 후예'가 먼저 발표됐다. 이 곡이 표절 논란으로 활동을 중단하면서 후속곡으로 '캔디' 활동이 시작됐고, 곡을 작곡한 장용진은 당시 H.O.T. 멤버들과 동갑인 고등학생이었다고 알려져 있다. 문희준의 파워레이서춤, 장우혁의 망치춤 등 멤버별 안무와 함께 털모자·털옷 패션이 10대 사이에서 유행하며 아이돌 최초의 메가 히트곡이자 길거리 패션 신드롬을 만들었다.$q$,
  usage_note = $q$1세대 아이돌 안무 문화의 대표 사례로 언급할 수 있다$q$,
  caution = null,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = null,
  year_precision = $q$unknown$q$,
  origin_year = 1996,
  source_work_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'mzgvq8xt';

update public.memes set safety_reviewed_at = null where short_id = 'mzgvq8xt';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'mzgvq8xt' and t.locale in ('zh', 'zh-tw');

update public.memes set
  summary = $q$2002 월드컵 붉은악마의 국민 박수 응원 구호$q$,
  description = $q$대표팀 경기에서 ‘대~한민국’을 외친 뒤 박수를 다섯 번 치는 응원 구호이자 응원 방식을 가리킨다. 2002년 한일 월드컵을 앞두고 경기장 응원에서 쓰였고, 한 기업 광고 ‘박수 다섯 번!’이 히트하면서 ‘대∼한민국’에 맞춘 박자가 굳어졌다는 설명이 있다. 이후 스포츠 경기 응원은 물론 국가대표 응원 장면을 이야기할 때 가볍게 인용하는 말로 쓰인다. 2006년 독일 월드컵 때는 현지 유럽 팬들이 이 구호를 따라 외쳤다는 보도도 나왔다. 기원이 되는 정확한 시작 시점은 확인되지 않았다.$q$,
  origin = $q$2002년 5월 4일 서울신문 칼럼은 월드컵 개막을 20여 일 앞둔 시점에 관중이 ‘대∼한민국’을 함께 외쳐 달라고 당부했다. 같은 칼럼은 대부분의 스포츠 응원 리듬이 박수 다섯 번으로 이어지며, 한 기업 CF ‘박수 다섯 번!’이 히트한 뒤 구호 리듬이 맞춰지기 시작했다고 설명한다. 2006년 6월 19일 스포츠경향 보도는 독일 라이프치히 경기장에서 유럽 팬들이 구호를 따라 외치고 박수를 쳤다고 전한다.$q$,
  usage_note = $q$국가대표 경기나 스포츠 응원 장면을 언급할 때 자연스럽게 인용하는 말로 쓴다. 박수 리듬까지 흉내 낼 때 가장 잘 통한다.$q$,
  caution = $q$상대 팀이나 선수를 깎아내리는 뜻으로 쓰면 응원의 의미를 잃는다. 스포츠와 무관한 자리에서 국가를 치켜세우는 뜻으로 쓰면 맥락이 어색하거나 불편하게 들릴 수 있다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "오늘 경기 다 같이 대~한민국! 짝짝짝짝짝!", "situation": "카톡"}, {"text": "이 응원 소리만 들어도 국뽕 차오른다", "situation": "SNS 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T15:27:07.935186+00:00$q$
where short_id = 'n2jxctj2';

update public.memes set safety_reviewed_at = null where short_id = 'n2jxctj2';

update public.memes set
  summary = $q$"친한 친구 이름 대기!" 구호에 한 명만 엉뚱한 이름을 대고 다음 장면에서 혼난 듯 등장하는 2026년 10월 숏폼 상황극$q$,
  description = $q$두 사람이 나란히 서서 "친한 친구 이름 대기!"라고 외친다. 한 명은 계속 옆 사람 이름을 말하고, 다른 한 명은 일부러 다른 이름을 댄다. 화면이 잠깐 꺼졌다가, 엉뚱한 이름을 댄 사람이 혼난 듯한 모습으로 다시 나오며 끝난다. 겉으로는 자유롭게 고르는 게임이지만 옆 사람은 자기 이름을 기대한다는 무언의 압박, 그리고 보여 주지 않은 중간 장면을 상상하게 하는 편집이 웃음 포인트다. 트렌드 뉴스레터 Trend A Word가 2026년 10월 14일 소개했고, NCT 127 도영이 올린 영상은 일주일 만에 667만 뷰를 기록했다. 친구뿐 아니라 가족·반려동물 조합으로도 찍는다.$q$,
  origin = $q$이전부터 있던 숏폼 포맷이 2026년 10월 아이돌들의 참여 영상으로 다시 크게 퍼졌다.$q$,
  usage_note = $q$사이가 좋은 두 사람이 찍을수록 재미있다. 화면이 다시 켜졌을 때의 표정과 흐트러진 모습으로 상황을 암시한다.$q$,
  caution = $q$질투를 과장한 연기다. 실제로 때리거나 위협하는 장면을 넣지 않고, 불편한 친구 관계를 공개하는 데 쓰지 않는다.$q$,
  usage_context = $q${"sns": "green", "work": "yellow", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "친한 친구 이름 대기! (나) 지은! (지은) …수빈!", "situation": "단짝과 릴스를 찍을 때"}, {"text": "제일 좋아하는 사람 이름 대기! 엄마는 나라고 했는데 나는 아빠라고 해 버림", "situation": "엄마와 딸 버전"}]$q$::jsonb,
  year_precision = $q$year$q$,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'n3gkrzah';

update public.memes set safety_reviewed_at = null where short_id = 'n3gkrzah';

update public.meme_translations t set status = 'machine' from public.memes m
 where m.id = t.meme_id and m.short_id = 'n3gkrzah' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$'Take the L(졌으면 인정해)'을 그대로 옮긴 말로, 초등학생 사이에 퍼진 놀림 섞인 춤 유행어$q$,
  description = $q$영어 속어 'Take the L'을 그대로 옮긴 말이다. L은 패배(Lose)를 뜻해 '졌으면 인정해'라는 놀림이 담겨 있다. 2018년 게임 '포트나이트'가 같은 이름의 감정 표현(이모트)을 내놓으며 춤 동작으로 알려졌고, 그해 월드컵 결승에서 프랑스의 앙투안 그리에즈만이 세리머니로 선보이기도 했다. 국내 유행은 로블록스 게임 'RIVALS'의 감정 표현에서 시작됐다. 로블록스 유튜버 권루트가 2026년 4월 25일 게임 속 춤을 현실에서 따라 하며 'L을 가져가'를 외친 쇼츠를 올렸고, 8월부터 틱톡과 숏폼을 타고 초등학생 사이로 크게 번졌다. 인스타그램 관련 게시물은 5000개를 넘었고, 배우 박한별과 '외출할 때 다회용기 가져가'로 바꾼 한국환경공단 같은 연예인·기관 계정도 따라 했다. 운동회에서 함께 추는 학생들도 생겼다. 소리만 들으면 '애를 가져가'로 들려 부모들이 뜻을 몰라 어리둥절했다는 보도도 이어졌다.$q$,
  origin = $q$2018년 포트나이트 이모트 'Take the L'에서 왔고, 국내에서는 권루트가 2026년 4월 25일 올린 로블록스 'RIVALS' 춤 따라 하기 쇼츠에서 'L을 가져가'가 퍼졌다.$q$,
  usage_note = $q$게임이나 내기에서 이긴 뒤 친구를 장난스럽게 놀릴 때 외치며 춤을 곁들인다. '다회용기 가져가'처럼 뒷말을 바꿔 쓰기도 한다.$q$,
  caution = $q$상대의 패배를 놀리는 뜻이라 실제로 실패해 속상한 사람에게 쓰면 상처가 된다. '애를 가져가'로 잘못 들릴 수 있어 어른들 앞에서는 뜻을 함께 설명하는 편이 낫다.$q$,
  usage_context = $q${"sns": "yellow", "work": "yellow", "family": "yellow", "friends": "yellow"}$q$::jsonb,
  usage_examples = $q$[{"text": "이번 판도 내가 이겼지? L을 가져가~", "situation": "친구와 게임에서 이긴 뒤"}, {"text": "애들이 외치는 거 '애를 가져가' 아니고 'L을 가져가'래요. 졌다는 뜻이라네요", "situation": "운동회 영상을 공유하는 학부모 단톡방에서"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2026,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T19:04:08.984688+00:00$q$
where short_id = 'nwrkxzua';

update public.memes set safety_reviewed_at = $q$2026-12-01T19:04:08.984688+00:00$q$ where short_id = 'nwrkxzua';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'nwrkxzua' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$세 개의 다리와 운동화를 가진 AI 상어로 알려진 이탈리안 브레인롯의 대표 캐릭터.$q$,
  description = $q$트랄랄레로 트랄랄라는 상어, 세 개의 다리, 파란 운동화를 합친 AI 생성 캐릭터로 유통되었다. 이름을 반복하는 노래처럼 들리는 음성과 이미지의 부조화가 핵심이다. 이후 다른 캐릭터와 대결하거나 친구·가족 관계를 맺는 2차 설정이 수없이 붙었지만, 이는 공식 설정이 아니라 사용자 공동 패러디에 가깝다. 이 항목의 대표 이미지는 특정 원본을 복제하지 않은 편집 일러스트로 운영한다.$q$,
  origin = $q$2025년 초부터 확산했다는 보도는 많지만, NYT가 연결한 초기 계정의 게시물이 삭제되어 있고 다른 사용자의 재업로드가 섞여 있다. 따라서 특정 계정을 확정적 원작자로 표기하지 않고, AP·NYT가 초기 대표 사례로 보도했다는 수준으로 설명한다.$q$,
  usage_note = $q$세 번 반복되는 이름의 리듬을 과장된 등장음이나 말이 안 되는 상황의 반응으로 쓴다. 원 음원을 모르는 상대에게는 캐릭터를 함께 설명해야 의미가 전달된다.$q$,
  caution = $q$초기에 결합된 일부 이탈리아어 음원에는 욕설과 신성모독으로 받아들여질 표현이 들어 있어, 어린이·학교·종교적 공간에서 음원 그대로의 재생을 피해야 한다. 운동화나 기존 파생 이미지를 상업 상품에 복제하면 상표·저작권 분쟁 위험이 있다.$q$,
  usage_context = $q${"sns": "yellow", "work": "gray", "family": "gray", "friends": "yellow"}$q$::jsonb,
  usage_examples = $q$[{"text": "트랄랄레로 트랄랄라처럼 등장했네.", "situation": "누군가 유난스럽게 등장할 때"}, {"text": "세 다리 상어면 트랄랄레로지.", "situation": "캐릭터 퀴즈를 할 때"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2025,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'py3fd5gq';

update public.memes set safety_reviewed_at = null where short_id = 'py3fd5gq';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'py3fd5gq' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$기분 좋을 때 외치는 감탄사. 2026년 다시 유행하며 '야르하다'로도 쓰임$q$,
  description = $q$기분이 좋거나 신날 때 '앗싸', '야호'처럼 외치는 감탄사다. 2026년 10대와 20대 사이에서 다시 크게 쓰이면서 '야르하다', '야르함'처럼 서술어로도 쓰이게 됐다. 2026년 4월 유튜브 채널 '유괴된돌고래'가 올린 44초짜리 '야르송 [수능금지곡]'은 460만 회 넘게 재생됐다. 새 유행어로 알려졌지만 쓰인 기록은 20년 넘게 거슬러 올라간다. 배우 봉태규는 SBS 라디오에서 2003년 영화 '바람난 가족'에서 애드리브로 '야르'를 처음 썼다며 자신이 대중매체 속 원조라고 말했다. 2006년 1월 네이버 오픈사전에는 10대들이 '좋다'는 뜻으로 쓰는 말로 올라왔고, 2008년 MBC '무한도전' 창작동요제 특집에서는 정형돈이 노래 중 '야르'를 외쳤다. 2026년 9월에는 2009년 KBS 드라마 '꽃보다 남자' 메이킹 영상 속 이민정이 아역 배우에게 '야르는 알지?'라고 묻는 장면이 다시 알려지며 세대 간 화제가 됐다.$q$,
  origin = $q$2000년대 초반부터 10대들이 쓰던 감탄사로, 봉태규는 2003년 영화 '바람난 가족' 애드리브를 대중매체 속 첫 사용으로 꼽았다. 2026년 SNS에서 다시 유행했다.$q$,
  usage_note = $q$좋은 일이 생겼을 때 문장 앞이나 끝에 '야르!'를 붙인다. 요즘은 '이 카페 조명 야르하다'처럼 마음에 드는 대상을 칭찬하는 서술어로도 쓴다.$q$,
  caution = $q$3040세대에게는 학창 시절 쓰던 옛 유행어로, 1020세대에게는 새 유행어로 받아들여져 같은 말을 두고 세대마다 느낌이 다르다. 예전에는 감탄사로만 쓰고 서술어로는 쓰지 않던 말이다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "시험 끝!!! 야르~ 오늘 노래방 간다", "situation": "기말고사가 끝났을 때"}, {"text": "여기 조명 완전 야르하다. 사진 맛집 인정", "situation": "분위기 좋은 카페를 발견했을 때"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T18:45:20.685136+00:00$q$
where short_id = 'qpgnpt7m';

update public.memes set safety_reviewed_at = $q$2026-12-01T18:45:20.685136+00:00$q$ where short_id = 'qpgnpt7m';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'qpgnpt7m' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$이어폰을 잊은 친구를 위해 직접 노래를 불러주는 상황극 밈$q$,
  description = $q$이어폰을 가져오지 않은 사람이 음악을 듣지 못하는 상황에서 다른 사람이 가까이 다가가 직접 노래를 불러주는 짧은 상황극이다. 공개된 에이티즈 채널 영상에서는 에어팟을 가져오지 않았다는 말에 다른 사람이 돕겠다고 하며 귀 가까이에서 노래한다. 평범한 불편을 친구의 과장된 도움으로 해결하는 모습이 웃음 요소다. 여행이나 이동 중이라는 상황을 덧붙이는 등 여러 방식으로 변형된다. 연결된 영상은 공개 참여 사례이며 최초 원본인지는 확인되지 않았다.$q$,
  origin = $q$인스타공백닷컴은 해외 숏폼에서 쓰이던 상황극이 2026년 여름 다시 주목받았다고 소개한다. 최초 게시자와 시작 시점은 확인되지 않았다.$q$,
  usage_note = $q$이어폰을 잊은 사람에게 친구가 직접 음악을 들려주는 장면을 연출할 때 쓴다.$q$,
  caution = null,
  usage_context = $q${}$q$::jsonb,
  usage_examples = $q$[{"text": "이어폰이 없으면 내가 불러 줄게.", "situation": "친구가 이어폰을 잊고 왔을 때"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-17T16:16:00.327927+00:00$q$
where short_id = 'qwgxkeva';

update public.memes set safety_reviewed_at = null where short_id = 'qwgxkeva';

update public.memes set
  summary = $q$블랙핑크 지수가 무대 직전 나지막이 말한 'Louder'를 들리는 대로 적은 2026년 11월 유행어$q$,
  description = $q$영어 Louder(더 크게)를 소리 나는 대로 옮긴 말이다. 2026년 11월 8일 SBS '인기가요'에서 블랙핑크 지수가 신곡 'ADDICTED' 무대를 시작하기 전, 환호하는 팬들에게 더 큰 호응을 끌어내려고 나지막이 "Louder"라고 말했다. 무표정한 얼굴과 정직한 발음, 그리고 뜨거운 함성 사이의 온도 차이가 웃음을 주며 밈으로 퍼졌다. 넷플릭스 코리아가 이 표현을 받아 쓰는 등 기업 계정도 가세했고, 뉴시스·머니투데이·스타뉴스가 11월 12~13일 이 현상을 보도했다. 머니투데이는 여름에 유행한 '라을라'에 빗대어 소개했다.$q$,
  origin = $q$2026년 11월 8일 SBS '인기가요'에서 블랙핑크 지수가 'ADDICTED' 무대 직전 팬들에게 한 말 "Louder"에서 나왔다.$q$,
  usage_note = $q$누가 박수를 치거나 칭찬했을 때 '더 크게 반응해 달라'는 장난스러운 호응으로 짧게 붙인다. 담담하게 한마디 얹는 말투가 포인트다.$q$,
  caution = $q$영어 발음을 놀리는 말로 쓰면 원래 흐름과 어긋난다. 'ADDICTED'가 곡 제목이고 '라우럴'은 곡 제목이 아니다.$q$,
  usage_context = $q${"sns": "green", "work": "yellow", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "라우럴.", "situation": "친구가 생일 축하 이모티콘을 하나만 보냈을 때"}, {"text": "방금 박수 뭐야… 라우럴!", "situation": "발표를 마치고 박수가 작을 때 단톡방에서"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'qzn5gs9f';

update public.memes set safety_reviewed_at = null where short_id = 'qzn5gs9f';

update public.meme_translations t set status = 'machine' from public.memes m
 where m.id = t.meme_id and m.short_id = 'qzn5gs9f' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$장동민의 2004년 경비 캐릭터 유행어$q$,
  description = $q$2004년 말부터 개그콘서트 봉숭아학당의 경비 역을 맡은 장동민이 '그까이꺼 그냥 뭐 대~충~'이라는 유행어로 어려운 일도 간단히 해결된다는 위트를 선보였다.$q$,
  origin = $q$2004년 11월 말부터 2006년 4월까지 방영된 KBS <개그콘서트> '봉숭아 학당'의 경비 아저씨 캐릭터에서 나온 유행어다. 2004년 KBS 공채 19기로 데뷔한 장동민이 충청도 사투리를 쓰는 경비원 역을 맡아, 수업 도중 불쑥 등장해 허풍을 늘어놓은 뒤 "그까이꺼 그냥 뭐 대~~충!"이라고 마무리하는 패턴으로 웃음을 줬다. 이 유행어는 데뷔와 동시에 장동민의 이름을 대중에게 각인시켰고, 이후 다양한 방송에서 인용·패러디됐다.$q$,
  usage_note = $q$어려운 일을 가볍게 넘길 때 사용$q$,
  caution = null,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = null,
  year_precision = $q$unknown$q$,
  origin_year = 2004,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'ra86attn';

update public.memes set safety_reviewed_at = null where short_id = 'ra86attn';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'ra86attn' and t.locale in ('ja', 'zh', 'zh-tw', 'en');

update public.memes set
  summary = $q$'곧 감'을 '곶감'으로 바꾼 "미안, 이제 곶감"에 맞춰 짧게 춤추는 왜요쌤의 2026년 가을 숏폼 챌린지$q$,
  description = $q$"미안, 이제 곶감"이라는 말에 맞춰 짧은 춤을 추는 숏폼 챌린지다. 여기서 곶감은 말린 감이 아니라 '곧 감'을 소리 나는 대로 바꾼 말장난으로, 약속에 늦은 사람이 "미안, 곧 갈게"를 장난스럽게 하는 말이다. 2026년 초 '윤정아 윤정아 왜요 쌤' 챌린지로 알려진 크리에이터 왜요쌤이 만들었고, 그의 유튜브 채널에는 10월 26일 '곶감 챌린지' 쇼츠가 처음 올라왔다. 짧게 반복되는 음원과 힘을 뺀 춤이 따라 하기 쉬워 왜요쌤 채널에는 가족, 다른 크리에이터와 함께 춘 곶감 챌린지 영상이 잇따라 올라왔다. 11월 9일에는 걸그룹 엔믹스의 릴리와 지우가 '미안 이제 곶감'이라는 제목으로 공식 유튜브 채널에 챌린지 영상을 올렸다. 춤 없이 지각한 친구가 단톡방에 "미안 이제 곶감"이라고만 보내는 식으로 말로도 쓴다.$q$,
  origin = $q$2026년 초 '윤정아' 챌린지로 알려진 크리에이터 왜요쌤이 10월 26일 유튜브 쇼츠에 올린 '곶감 챌린지'에서 시작됐다.$q$,
  usage_note = $q$약속에 조금 늦을 때 "곧 갈게" 대신 "미안 이제 곶감"이라고 보낸다. 실제로 출발했는지 애매할 때 쓰는 핑계 같은 말이라는 점이 웃음 포인트다.$q$,
  caution = $q$왜요쌤의 이전 영상인 '윤정아' 챌린지와는 다른 챌린지다. 실제로 많이 늦어 놓고 이 말로만 넘기면 상대가 더 서운해할 수 있으니 장난이 통하는 사이에서 쓴다.$q$,
  usage_context = $q${"sns": "green", "work": "yellow", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "미안 이제 곶감… 지금 신발 신는 중.", "situation": "약속 시간 10분 전 친구가 어디냐고 물을 때"}, {"text": "먼저 주문해 주세요. 저 이제 곶감입니다.", "situation": "팀 점심 장소에 혼자 늦을 때"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'rqjcm7af';

update public.memes set safety_reviewed_at = null where short_id = 'rqjcm7af';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'rqjcm7af' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$1998년 농심 생생우동 CF에서 배우 김현주가 남긴 카피$q$,
  description = $q$1998년 농심 생생우동 광고에서 배우 김현주가 젓가락으로 면을 들며 말한 '국물이 끝내줘요'가 전국적 유행어가 됐다. 라면·국물 요리를 먹을 때 감탄사처럼 따라 하는 문화가 오래 이어졌다.$q$,
  origin = $q$농심 생생우동 TV광고에서 배우 김현주가 우동을 먹으며 남긴 카피다. 무명에 가까웠던 김현주는 이 광고 한 편으로 스타덤에 올랐고, '국물이 끝내줘요'는 각종 예능·쇼 프로그램에서 패러디되며 전국적 유행어가 됐다. 이후 30년 가까이 생생우동 브랜드를 상징하는 문구로 재사용되고 있다. 다만 웹검색으로 확인된 다수 자료는 광고 최초 방영을 1997년으로 기록하고 있어, 1998년으로 알려진 기존 정보와는 시점이 엇갈린다.$q$,
  usage_note = $q$국물 요리를 맛있게 먹었을 때 감탄사로 따라 할 수 있다$q$,
  caution = null,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = null,
  year_precision = $q$unknown$q$,
  origin_year = 1998,
  source_work_year = null,
  content_reviewed_at = null
where short_id = 'rst6agpj';

update public.memes set safety_reviewed_at = null where short_id = 'rst6agpj';

update public.memes set
  summary = $q$인천공항에서 외국인 관광객이 번역 화면으로 바나나맛우유 양보를 청한 사연이 2026년 10~11월 화제가 되며 퍼진 말$q$,
  description = $q$외국인 관광객이 바나나맛우유를 양보해 달라며 내민 번역 문구에서 나온 말이다. 한 시민이 2026년 10월 24일 SNS의 인천공항 편의점 바나나맛우유 사진 게시물에 댓글로 사연을 남겼다. 공항 편의점에서 이른바 '뚱바'를 사려는데 한 외국인 관광객이 휴대전화 번역 화면을 보여 줬고, 화면에는 "너는 한국인이니까 언제든 먹을 수 있으니 나에게 양보해 줄래?"라고 적혀 있었다. 그는 흔쾌히 우유를 건넸다고 적었고, 이 댓글은 '좋아요' 1만2000여 개를 받으며 여러 곳으로 옮겨졌다. 제조사 빙그레는 이 시민을 찾아 "외국인의 과감한 요청에 기꺼이 양보하는 투철한 희생정신"을 치하하는 '명예 앰배서더' 상장과 기념품을 보냈다. 빙그레 공식 계정은 "양보해주신 건 '단지' 한 병, 전해진 감동은 단지 그 이상"이라는 댓글을 달았고, 11월 16일에는 바나나맛우유를 양보하거나 선물한 사연을 받는 명예 앰배서더 모집 이벤트를 열었다. KBS 뉴스도 11월 15일 이 사연을 소개했다.$q$,
  origin = $q$2026년 10월 한 시민이 인천공항 편의점에서 외국인 관광객에게 바나나맛우유를 양보한 경험을 SNS 댓글로 올린 데서 시작됐다.$q$,
  usage_note = $q$마지막 하나 남은 간식이나 한정판을 두고 '넌 언제든 먹을 수 있잖아'라는 논리로 양보를 청할 때 빌려 쓴다. 번역기 화면을 내미는 시늉을 곁들이면 원래 장면과 가까워진다.$q$,
  caution = $q$사연의 주인공은 이름이 알려지지 않은 일반인이다. 외국인 관광객을 비꼬거나 특정 국적을 탓하는 말로 쓰면 양보와 감사로 끝난 원래 맥락과 어긋난다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "선배님은 언제든 드실 수 있잖아요. 이건 제가 먹을게요.", "situation": "탕비실에 과자가 하나 남았을 때"}, {"text": "그래, 한국인은 언제든 먹잖아. 너 가져.", "situation": "해외에서 놀러 온 친구가 마지막 바나나우유를 집었을 때"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'tj5rze52';

update public.memes set safety_reviewed_at = null where short_id = 'tj5rze52';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'tj5rze52' and t.locale in ('zh', 'zh-tw', 'en', 'ja');

update public.memes set
  summary = $q$공간·시간 지배자 등 게임 판도를 바꾸는 능력을 부여한 런닝맨 초능력 시리즈의 시초$q$,
  description = $q$런닝맨 초능력자 특집은 출연자 일곱 명에게 각기 다른 초능력을 주고 서로 겨루게 한 SBS 런닝맨의 크리스마스 특집을 가리킨다. 유재석은 공간 지배자, 하하는 시간 지배자, 지석진은 불사조, 이광수는 데스노트처럼 게임의 판도를 흔드는 능력을 받았고, 분신과 예지 같은 능력도 등장했다. 특집은 '제2대 최강자'를 가리는 대결로 끝났다. 제작진이 여러 차례 최고의 특집으로 꼽을 만큼 호응을 얻었고, 이후에도 비슷한 능력 설정의 레이스가 다시 만들어져 런닝맨 게임 포맷의 대표적인 갈래로 자리 잡았다.$q$,
  origin = $q$2011년 12월 25일 SBS 런닝맨 74회 '메리메리 크리스마스 특집'으로 방송됐다. 위키백과의 회차 목록에 따르면 같은 해 12월 12일 고양 킨텍스에서 촬영됐고 게스트 없이 멤버끼리 대결했으며 개리가 우승해 유럽 여행권을 받았다. 이후 196회와 509회에서 비슷한 능력 레이스가 이어졌다.$q$,
  usage_note = $q$한 사람의 특수한 능력이나 규칙 때문에 판이 뒤집히는 게임, 예능 얘기를 할 때 어울린다. 런닝맨 팬끼리 명장면이나 최강자전을 회고할 때 회차명으로 쓰기 좋다.$q$,
  caution = $q$초능력을 소재로 한 런닝맨 회차가 여러 번 있어서 후속 회차와 혼동하기 쉽다. 74회를 가리킨다면 2011년 크리스마스 특집이라고 밝혀야 하며, 방송을 보지 않은 사람에게는 맥락이 전달되지 않는 내부 농담일 수 있다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "시간 지배자 하하 나왔던 런닝맨 초능력자 특집 다시 보는데 왜 이렇게 재밌냐", "situation": "예능 얘기를 하는 단톡방"}, {"text": "이 카드 하나로 뒤집히네 완전 초능력자 특집이다 ㅋㅋ", "situation": "보드게임 중 특정 카드가 판을 뒤집었을 때"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2011,
  source_work_year = null,
  content_reviewed_at = $q$2026-12-01T15:27:07.935186+00:00$q$
where short_id = 'u5w3wz3t';

update public.memes set safety_reviewed_at = null where short_id = 'u5w3wz3t';

update public.memes set
  summary = $q$테슬라가 2026년 10월 공개한 '하늘을 나는' 로드스터 시연을 기업 광고와 AI 영상으로 흉내 낸 패러디 유행$q$,
  description = $q$테슬라가 공개한 '하늘을 나는' 스포츠카 로드스터의 시연 장면을 흉내 낸 패러디 놀이다. 테슬라는 2026년 10월 15일(현지시각) 미국 텍사스주 맥그레거의 스페이스X 시험장에서 2세대 로드스터를 공개했다. 차가 롤러코스터처럼 휘어진 트랙을 타고 올라 뒤집힌 채 멈췄다가 가스를 뿜으며 내려오고, 나란히 선 차 다섯 대를 향해 달리다 솟구쳐 한 바퀴 돈 뒤 착지하는 장면이 퍼졌다. 일론 머스크는 이 시연이 AI가 아니라는 걸 증명하려면 관객이 필요하다고 말했다. 이후 도미노피자는 피자가 경사로를 타고 솟구쳐 회전하는 영상을, 맥도날드는 차들이 공중을 날아 드라이브스루로 들어가는 영상을, 이케아는 발사대 위 밥솥이 증기를 뿜으며 날아오르는 광고를 올렸다. 누리꾼들은 생성형 AI로 로드스터가 공중에서 택배를 건네거나 마지막 남은 주차 자리를 공중제비로 가로채고, 끊어진 다리를 뛰어넘는 영상을 만들었다. 날아오르는 순간 차 안에 커피가 쏟아지는 식의 현실 반전도 단골 소재다.$q$,
  origin = $q$2026년 10월 15일(현지시각) 테슬라가 공개한 2세대 로드스터의 공중 회전 시연을 기업과 누리꾼이 패러디하면서 퍼졌다.$q$,
  usage_note = $q$막히는 길이나 꽉 찬 주차장처럼 날아서라도 벗어나고 싶은 상황에 로드스터 시연을 빗댄다. 무엇이든 경사로를 타고 솟구쳐 한 바퀴 도는 구도가 기본이다.$q$,
  caution = $q$누리꾼 패러디는 대부분 AI로 만든 가상 영상이라 실제 장면처럼 퍼뜨리면 오해를 부른다. 로드스터의 출시 일정이나 실제 비행 성능을 설명하는 자료로 쓰지 않는다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "지금 로드스터였으면 한 바퀴 돌고 집 앞에 착지했다.", "situation": "퇴근길 정체에 갇혔을 때"}, {"text": "마지막 자리, 테슬라 패러디처럼 공중제비로 들어가고 싶다.", "situation": "주차장을 세 바퀴째 돌 때"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'ujgvhuha';

update public.memes set safety_reviewed_at = null where short_id = 'ujgvhuha';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'ujgvhuha' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$AI로 만든 동물·사물 혼합 캐릭터와 의사 이탈리아어 내레이션을 결합한 2025년의 초현실주의 인터넷 밈 흐름.$q$,
  description = $q$이탈리안 브레인롯은 현실에 없는 동물과 사물을 합친 AI 이미지, 의미보다 리듬을 앞세운 의사 이탈리아어 이름, 합성 음성을 반복하는 밈 문법이다. 트랄랄레로 트랄랄라와 발레리나 카푸치나 같은 캐릭터가 서로 관계를 맺는 패러디와 게임으로 확장되며 세대 내부의 암호처럼 쓰였다. 하나의 작품이나 공식 설정이 아니라 수많은 사용자가 변형한 장르에 가까우며, 개별 캐릭터의 창작자와 첫 게시물 귀속은 항목별로 다르거나 확인되지 않았다.$q$,
  origin = $q$2025년 초 쇼트폼에서 넓게 보이기 시작했다는 보도가 일치하지만, 삭제된 게시물과 재업로드가 많아 장르 전체의 단일 최초 작자나 정확한 시작일을 확정하기는 어렵다. AP와 NYT는 트랄랄레로를 초기 핵심 사례로 소개한다.$q$,
  usage_note = $q$말이 안 되는 조합이나 반복 리듬 자체를 웃음거리로 삼거나, 빠른 AI 제작물의 느낌을 설명할 때 장르명으로 쓴다. 특정 음원을 그대로 재사용하기보다 맥락을 알아듣는 사람끼리 짧게 인용하는 편이 안전하다.$q$,
  caution = $q$일부 유행 음원에는 욕설·신성모독으로 받아들여질 표현이 있다. 어린이에게 노출하거나 종교적 맥락에서 쓰기 전에는 음원 내용을 먼저 확인해야 한다. 캐릭터의 브랜드 신발·파생 이미지는 상표와 저작권 문제가 생길 수 있으므로 상업적 복제를 피한다.$q$,
  usage_context = $q${"sns": "green", "work": "yellow", "family": "yellow", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "이거 완전 이탈리안 브레인롯 문법이네.", "situation": "친구가 새 AI 캐릭터를 보여 줄 때"}, {"text": "설정보다 리듬으로 보는 브레인롯 계열이야.", "situation": "의미 없는 반복 영상을 설명할 때"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2025,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'us5jg4gj';

update public.memes set safety_reviewed_at = null where short_id = 'us5jg4gj';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'us5jg4gj' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$게임 인사 GG를 '줴줴'로 늘여 읽어 '끝났다, 망했다'를 장난스럽게 말하는 유행어$q$,
  description = $q$'줴줴이야'는 게임이 끝날 때 주고받는 인사 'GG(Good Game)'를 '지지' 대신 '줴줴'로 늘여 발음하고 끝에 '이야'를 붙인 유행어다. 원래 GG는 좋은 경기였다는 뜻의 인사로, 진 쪽이 패배를 받아들이며 먼저 치는 경우가 많다. 위키트리는 온라인 커뮤니티를 인용해 SOOP 스트리머 저라뎃(JustLikeThat)이 리그 오브 레전드 대회에 나가 다른 팀 경기를 지켜보다 승부가 한쪽으로 기울자 '줴줴이야'를 거듭 외친 장면이 짧은 클립으로 퍼졌다고 전했다. 저라뎃의 유튜브 채널에는 2025년 4월 '첫 발로란트 대회에서 킬 1등 아 줴줴~이야!'라는 제목의 영상도 올라와 있다. 처음에는 게임에서 졌을 때 쓰던 말이 지금은 시험을 망쳤거나 약속에 늦을 게 확실해졌을 때처럼 상황이 이미 기울었을 때 하는 푸념으로 넓어졌다. 2026년 10월 NCT 지성은 위버스 라이브에서 팬이 이 말을 아느냐고 묻자 '이건 하지 말랬었는데'라고 답했고, 11월에는 배우 고수가 SNS에 '열차, 힐링 줴줴이야'라고 적었다가 문구를 세 번 고친 일이 기사로 다뤄졌다. 인터넷에서는 '엄', '예?', '티~원' 같은 말과 한 묶음처럼 쓰이기도 한다.$q$,
  origin = $q$SOOP 스트리머 저라뎃이 리그 오브 레전드 대회에서 다른 팀 경기를 보다가 GG를 '줴줴이야'로 외친 장면이 클립으로 퍼졌다는 것이 커뮤니티에 전해지는 유래다.$q$,
  usage_note = $q$일이 이미 틀어져 되돌리기 어렵다는 걸 장난스럽게 인정할 때 쓴다. 앞에 '아'를 붙이고 끝을 길게 늘여 '아 줴줴이야~'처럼 말해야 말맛이 산다.$q$,
  caution = $q$경기를 마친 상대에게 인사 대신 쓰면 놀리는 말로 들릴 수 있다. NCT 지성이 라이브에서 쓰지 말라는 당부를 받았다고 내비쳤을 만큼 공식 자리나 업무 대화에는 맞지 않는다. 중국어가 아니라 GG를 늘여 읽은 소리다.$q$,
  usage_context = $q${"sns": "yellow", "work": "yellow", "family": "yellow", "friends": "yellow"}$q$::jsonb,
  usage_examples = $q$[{"text": "마감 10분 남았는데 파일 날아감… 아 줴줴이야", "situation": "과제 파일이 날아갔을 때 단톡방에서"}, {"text": "한타 졌다, 이 판 줴줴이야~", "situation": "게임에서 한타를 크게 졌을 때"}]$q$::jsonb,
  year_precision = $q$approximate$q$,
  origin_year = 2026,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T18:41:11.185+00:00$q$
where short_id = 'uvft4u9n';

update public.memes set safety_reviewed_at = $q$2026-12-01T18:41:11.185+00:00$q$ where short_id = 'uvft4u9n';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'uvft4u9n' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$1994년 '인생극장' 코너가 만든 국민 선택 유행어$q$,
  description = $q$MBC '일요일 일요일 밤에'의 코너 '인생극장'에서 이휘재가 두 갈래 선택지 앞에서 마음을 정하며 외치던 대사다. 인생극장은 사소한 상황에서 주인공이 어느 쪽을 고르느냐에 따라 전혀 다른 결말이 이어지는 형식의 코미디로, 영화 '슬라이딩 도어즈'를 떠올리게 하는 구성이었다. 대표 장면은 수영장 안전요원이던 이휘재가 물소리를 듣고 나가 볼지 망설이다 '그래, 결심했어!'를 외치며 달려가는 모습이며, 주먹을 쥐었다 내리며 외치는 동작이 함께 기억된다. 지금은 점심 메뉴를 고르는 일부터 이직이나 결혼 같은 큰 결정까지, 고민 끝에 마음을 정한 순간을 장난스럽게 알릴 때 쓴다.$q$,
  origin = $q$1994년 방송된 MBC '일요일 일요일 밤에'의 '인생극장' 코너에서 나왔다. OSEN은 이 코너가 1993~1994년 이휘재를 전국적인 스타로 만들었다고 소개하며, 결정의 순간 주먹을 쥐고 외치는 이 대사가 다음 전개에 대한 시청자의 기대를 키웠다고 전한다.$q$,
  usage_note = $q$메뉴 고르기, 여행지 정하기, 구매 버튼 누르기처럼 망설이던 일에 결론을 냈을 때 장난스럽게 선언하는 말로 어울린다. 선택지 두 개를 나란히 보여 준 뒤 이 대사를 붙이면 원래 코너의 맛이 산다.$q$,
  caution = $q$진지하게 고민하는 사람에게 결정을 재촉하며 쓰면 놀리는 말처럼 들릴 수 있다. 큰 결정에 이 말을 붙일 때는 상대가 가볍게 받아들일 분위기인지 먼저 살피는 것이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "치킨이냐 피자냐 고민하다가… 그래, 결심했어! 치킨이다", "situation": "친구들과 저녁 메뉴 정하는 단톡방"}, {"text": "장바구니에 3주 묵혀 둔 거 오늘 결제했다. 그래, 결심했어!", "situation": "SNS 구매 인증 캡션"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 1994,
  source_work_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = 'v2kq6jp9';

update public.memes set safety_reviewed_at = null where short_id = 'v2kq6jp9';

update public.memes set
  summary = $q$유튜브 '디바마을 퀸가비'에서 또또가 배우 박진영 앞에서 즉석으로 부른 노래가 2026년 11월 다시 퍼진 밈$q$,
  description = $q$유튜브 '디바마을 퀸가비'의 출연자 또또가 배우 박진영(갓세븐 진영)을 위해 즉석에서 부른 노래 '진영과 나'에서 나온 밈이다. 또또는 수면 내시경을 받다가 박진영과 바닷가 데이트를 하는 꿈을 꿨다고 말했고, 제작진이 실제로 박진영을 섭외해 2025년 7월 11일 공개된 EP46 '개꿈인줄 알았는데 예지몽'에서 두 사람이 만났다. 영상 끝부분에 노래를 부탁받은 또또가 "진영과 나, 진영과 나, 너와 나는 어떤 사이일까?"로 시작하는 노래를 부르고 제목을 '진영과 나'라고 붙였다. 진지한 표정으로 단순한 가사를 반복하는 노래는 2026년 11월 다시 퍼져 '진영과 나 챌린지'가 됐다. 가사를 바꿔 쓰는 게시물, 박진영이 나온 드라마 장면에 노래를 입힌 영상, 네컷 사진을 이용한 영상이 나왔고, 박진영 영상만 봐도 이 노래가 자동 재생된다는 반응이 이어졌다. 또또는 2026년 5월 자신의 채널에 박진영을 다시 만난 영상을 올리며 "너와 나는 또 볼 수 있는 사이일까?"라고 가사를 바꿔 적기도 했다.$q$,
  origin = $q$2025년 7월 11일 유튜브 '디바마을 퀸가비' EP46에서 또또가 배우 박진영 앞에서 부른 노래 '진영과 나'에서 시작됐다.$q$,
  usage_note = $q$애매한 관계를 말할 때 이름만 바꿔 "○○과 나, ○○과 나, 너와 나는 어떤 사이일까?"라고 노래하듯 늘여 말한다. 진지한 표정으로 부를수록 웃기다.$q$,
  caution = $q$노래 속 진영은 JYP엔터테인먼트 대표 박진영이 아니라 배우 박진영(갓세븐 진영)이다. 실존 인물을 향한 짝사랑 노래이니 당사자를 곤란하게 만드는 댓글로 쓰지 않는다.$q$,
  usage_context = $q${"sns": "green", "work": "yellow", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "헬스장과 나, 헬스장과 나, 너와 나는 어떤 사이일까?", "situation": "헬스장 회원권만 끊고 한 달째 안 갔을 때"}, {"text": "이 장면 보자마자 진영과 나 자동 재생됨.", "situation": "최애 배우의 새 드라마 예고편을 공유할 때"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2025,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'vmyzpbcj';

update public.memes set safety_reviewed_at = null where short_id = 'vmyzpbcj';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'vmyzpbcj' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$1박2일에서 시작해 전 국민 유행어가 된 운·불운 게임 방식$q$,
  description = $q$복불복은 운수를 뜻하는 말로, KBS 2TV 예능 '1박2일'에서 잠자리나 식사를 걸고 벌인 운에 따른 게임 방식을 가리킨다. 이 프로그램은 2007년 8월 5일 첫 방송을 시작했으며, 야외 여행 중 벌이는 복불복 게임이 프로그램을 대표하는 장치로 자리 잡았다. 2013년 경남신문 기사는 복불복이 '벌칙을 정하는 게임'의 대명사가 됐을 정도라고 전했다. 초기 출연진은 강호동, 이수근, 은지원, 노홍철, 지상렬, 김종민이었으며, 콧김으로 촛불을 끄는 등 자연경관 속 대결 게임이 시청자의 호응을 얻었다는 평가가 있다.$q$,
  origin = $q$KBS 2TV 예능 '1박2일'(2007년 8월 5일 첫 방송)의 복불복 게임에서 비롯된 말이다. 방송 초기 어느 시점에 유행어가 됐는지는 확인된 자료가 없어 정확한 연도는 특정하지 않는다.$q$,
  usage_note = $q$운에 따라 벌칙이나 보상이 갈리는 상황을 가볍게 말할 때 쓴다. 점심 내기나 역할 분담처럼 가벼운 결정에 붙이면 자연스럽고, 실패 책임을 특정인에게 몰아가는 맥락에서는 쓰지 않는 편이 낫다.$q$,
  caution = $q$방송에서 출연자가 벌칙을 맡는 장면이 많아, 이를 인용할 때 실제 인물을 조롱하는 식으로 쓰지 않도록 주의해야 한다. 방송 장면 캡처나 클립을 그대로 가져오면 방송사의 저작권 문제가 생길 수 있다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "오늘 저녁 메뉴는 복불복으로 정하자", "situation": "카톡"}, {"text": "이번 조 편성은 완전 복불복이네, 걸린 사람 고생 각", "situation": "SNS 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2008,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-12-01T15:27:07.935186+00:00$q$
where short_id = 'wtcrevxq';

update public.memes set safety_reviewed_at = null where short_id = 'wtcrevxq';

update public.memes set
  summary = $q$1975년 출시된 농심라면의 광고 카피로 전국적 인기를 끈 말$q$,
  description = $q$'형님 먼저, 아우 먼저'는 농심라면의 광고 문구로 유명해진 말이다. 서로 상대를 먼저 챙기며 양보하는 뜻으로 읽혀서, 음식을 권하거나 순서를 양보하는 장면에서 정겨운 농담으로 인용된다. 이 문구는 1975년 농심라면이 출시될 때의 광고 카피였고, 당시 롯데공업이던 회사가 1978년 사명을 농심으로 바꾸는 계기가 된 라면의 대표 카피로 알려져 있다. 2025년에 농심이 창립 60주년을 맞아 농심라면을 다시 내놓으면서 이 문구도 현대적으로 재해석되었다.$q$,
  origin = $q$1975년 농심라면 출시 때의 광고 카피로 전해진다. 당시 25원이던 이 라면은 정겨운 카피 덕에 전국적으로 인기를 얻었고, 회사가 1978년 농심으로 이름을 바꿀 때 이 라면이 사명의 유래가 되었다고 한다. 2025년에는 출시 당시 포장 디자인을 이어받은 재출시판이 나왔다. 광고에 출연한 인물은 열어본 자료에서 확인하지 못했다.$q$,
  usage_note = $q$여럿이 음식을 나누거나 마지막 한 점을 서로 양보할 때, 문을 먼저 지나가라고 권할 때 장난스럽게 인용하면 어울린다. 어른 세대와 대화할 때 옛 광고 이야기로 친근함을 더하기에도 좋다.$q$,
  caution = $q$형과 아우를 가르는 표현이라 나이나 성별, 직급에 따른 위계를 강조하는 말로 들릴 수 있다. 격식 있는 자리에서 윗사람에게 먼저 하라는 뜻으로 가볍게 던지면 오히려 무례해 보일 수 있으니 친한 사이에서만 쓰는 것이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "마지막 건 형님먼저 아우먼저~ 식기 전에 누가 드세요ㅋㅋ", "situation": "회식 자리에서 마지막 만두 한 알이 남았을 때"}, {"text": "저는 다 괜찮아요. 형님먼저 아우먼저, 먹고 싶은 거 먼저 고르세요!", "situation": "팀 단톡방에서 점심 메뉴를 정할 때"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  content_reviewed_at = $q$2026-12-01T15:27:07.935186+00:00$q$
where short_id = 'xawqwxax';

update public.memes set safety_reviewed_at = null where short_id = 'xawqwxax';

update public.memes set
  summary = $q$아일릿 신곡 '체포하겠어'의 호루라기 사운드에 맞춰 호루라기를 부는 시늉을 하고 손가락 총을 쏘는 숏폼 댄스 챌린지$q$,
  description = $q$걸그룹 아일릿(ILLIT)의 미니 5집 'BREAK EVEN' 타이틀곡 '체포하겠어'의 포인트 안무를 따라 하는 챌린지다. 반복되는 호루라기 소리에 맞춰 호루라기를 부는 시늉을 하고 손가락으로 총 모양을 만들어 쏘는 동작이 핵심이다. 아이유, 아이브 레이 등 다른 가수와 프로파일러 출신 권일용 교수까지 참여한 영상이 화제가 되며 숏폼에서 널리 퍼졌다.$q$,
  origin = $q$아일릿이 2026년 10월 5일 챌린지 티저를, 10월 18일 공식 챌린지 영상을 공개했고 곡은 10월 26일 발매됐다.$q$,
  usage_note = $q$포인트 안무를 따라 하는 챌린지 영상에 쓴다.$q$,
  caution = $q$경찰 제복 콘셉트 의상을 두고 성별 고정관념 논란도 있었으니, 실제 경찰·단속 상황을 희화화하는 용도로는 쓰지 않는 편이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "yellow", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "호루라기 소리 나오면 손가락 총! 체포하겠어 챌린지 🚨", "situation": "SNS 캡션"}, {"text": "오늘 체포하겠어 챌린지 찍을 사람 손", "situation": "단톡방"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = null
where short_id = 'xb493bq3';

update public.memes set safety_reviewed_at = null where short_id = 'xb493bq3';

update public.meme_translations t set status = 'machine' from public.memes m
 where m.id = t.meme_id and m.short_id = 'xb493bq3' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$방송인 붐이 아일릿 신곡에 붙인 유행어가 만든 리믹스 챌린지$q$,
  description = $q$tvN 〈놀라운 토요일〉에서 방송인 붐이 걸그룹 아일릿의 신곡 '잇츠 미' 무대를 보다가 비트에 맞춰 즉흥으로 외친 말이 밈이 된 것이다. 원곡 박자에 어색할 만큼 잘 맞아 스튜디오가 웃음바다가 됐고, 팬들 사이에서는 이 외침이 원곡보다 중독적이라는 반응이 나왔다. 아일릿은 공식 계정으로 붐이 테크노 비트 위에서 이 말을 외치는 리믹스 챌린지 영상을 공개해 밈을 활동 콘텐츠로 끌어들였다. 말뜻은 문 앞에서 나오지 않으면 쳐들어가겠다는 장난스러운 엄포라서, 약속 장소에 나타나지 않는 친구를 재촉하는 농담으로도 쓸 수 있다.$q$,
  origin = $q$MHN스포츠 보도에 따르면 2026년 5월 2일 방송된 〈놀라운 토요일〉에서 붐이 아일릿의 '잇츠 미' 무대 직후 이 말을 외쳤고 장면이 온라인으로 퍼졌다. 5월 9일에는 아일릿이 붐이 참여한 리믹스 챌린지 영상을 공식 계정에 올렸고, 같은 날 열린 팬 미팅에서는 멤버들도 몰랐던 리믹스 버전이 깜짝 공개됐다.$q$,
  usage_note = $q$신곡 챌린지나 예능 패러디 영상에 쓰기 좋고, 약속에 늦는 친구를 가볍게 재촉하는 단톡방 농담으로도 어울린다. 리믹스 비트에 맞춰 외치면 원래 장면의 맛이 산다.$q$,
  caution = $q$특정 가수의 활동곡과 엮인 밈이라 곡이나 방송을 모르는 사람에게는 뜻이 잘 전달되지 않는다. 문자 그대로는 협박처럼 들리는 말이므로 실제로 화가 난 상황이나 진지한 갈등 장면에서 쓰면 오해를 살 수 있고, 모르는 사람의 집이나 사무실을 두고 농담하는 것은 피해야 한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "집 앞인데 안 나오면 쳐들어간다 진짜ㅋㅋ", "situation": "약속에 늦는 친구에게 보내는 단톡방 메시지"}, {"text": "붐 버전 리믹스에 맞춰 찍어봤다. 안 나오면 쳐들어간다!", "situation": "아일릿 리믹스 챌린지 영상 캡션"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2026,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = 'xedax3m5';

update public.memes set safety_reviewed_at = null where short_id = 'xedax3m5';

update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at from public.memes m
 where m.id = t.meme_id and m.short_id = 'xedax3m5' and t.locale in ('en', 'ja', 'zh', 'zh-tw');

update public.memes set
  summary = $q$베트남 힙합 서바이벌 프로그램 '랩 비엣' 참가자 7dnight의 후렴구 "괜찮아~ 딩딩딩딩딩"이 SNS 알고리즘을 점령한 밈.$q$,
  description = $q$베트남 래퍼 7dnight의 곡 'Khong Sao Ca'(영어 번역 'No Problem', 2024년 11월 발매)와 연결된 밈으로, 한국 SNS에서는 '괜찮아~ 딩딩딩딩딩'이라는 말과 춤으로 2025년 초 유행했다. 위픽레터는 인도네시아 스트리머 알딘 테가르가 방송에서 무심코 한 말이 출발점이라고 소개했다. 괜찮은 척하는 모습을 웃기게 표현하는 분위기라 위로나 응원의 말로 쓰인다. 에스파, 세븐틴, NMIXX 등 한국 아티스트가 춤 트렌드에 참여했다는 보도도 있다.$q$,
  origin = $q$위픽레터는 인도네시아 스트리머 알딘 테가르의 방송 속 무심코 한 말이 밈의 출발점이라고 소개했다. 베트남 래퍼 7dnight은 Rap Viet 시즌4 브레이크스루 무대에서 이 곡을 처음 선보였고, 2024년 11월 발매 후 틱톡 조회수 10억 회 이상을 기록했다는 보도가 있다.$q$,
  usage_note = $q$위로나 응원의 뉘앙스로 쓰거나, 괜찮은 척하는 상황을 농담처럼 말할 때 어울린다.$q$,
  caution = $q$알딘 테가르의 말과 7dnight의 곡이 어떻게 이어졌는지 두 페이지 모두 충분히 설명하지 않는다. '알딘의 멜로디를 7dnight이 랩으로 재해석했다'처럼 원곡 관계를 단정하면 안 되며, 2025년 초 유행 기준으로만 쓰는 것이 좋다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "괜찮아~ 딩딩딩딩딩 ㅋㅋ 다음엔 더 잘 될 거야.", "situation": "친구가 시험을 망쳤을 때 카톡"}, {"text": "이 챌린지 영상 보니까 괜찮아 딩딩딩딩딩 생각난다.", "situation": "아이돌 챌린지 영상 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2025,
  source_work_year = null,
  meme_first_seen_year = null,
  korea_viral_year = null,
  content_reviewed_at = $q$2026-11-20T09:00:00+00:00$q$
where short_id = 'zcg68bbz';

update public.memes set safety_reviewed_at = null where short_id = 'zcg68bbz';

update public.memes set
  summary = $q$고등학생들의 마지막 문제 도전을 다룬 KBS 장수 퀴즈 코너$q$,
  description = $q$KBS가 고등학생을 대상으로 방영한 청소년 퀴즈 프로그램이다. 출연 학생들이 문제를 하나씩 풀면서 틀리면 탈락하고, 끝까지 남은 학생이 50문제를 모두 맞히면 골든벨을 울리는 방식이다. 2002년 무렵에는 매주 일요일 저녁 KBS1에서 방송됐다는 기사가 있다. 1999년 1월 8일 방송을 시작해 2020년 6월 28일 종영했고, 위키백과는 2002년 한국방송대상 어린이·청소년 부문 수상 기록도 함께 정리한다. 방송 제목의 '마지막 문제'라는 말은 긴장된 최종 순간을 가리키는 표현으로 빌려 쓰인다.$q$,
  origin = $q$한국어 위키백과는 1999년 1월 8일 KBS '접속! 신세대' 코너로 편성되어 시작했고, 같은 해 9월 3일 독립 편성됐다고 정리한다. 2001년 서울신문 기사와 2002년 씨네21 기사는 이 프로그램을 고교생 대상 퀴즈로 소개한다. 코너 시작 경위는 위키백과 한 곳에서만 확인됐다.$q$,
  usage_note = $q$결정적인 마지막 순간이나 최종 관문을 표현할 때 방송 제목을 빌려 가볍게 인용한다. 긴장감이 큰 상황을 농담으로 말할 때 어울린다.$q$,
  caution = $q$시작 연도와 종영 연도는 위키백과 정보가 기준이라 인용 전에 KBS 공식 자료로 다시 확인하는 것이 좋다. 방송 장면을 캡처해 쓸 때는 출연 학생의 얼굴이나 이름이 드러나지 않게 주의한다.$q$,
  usage_context = $q${"sns": "green", "work": "green", "family": "green", "friends": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "이제 마지막 문제야, 골든벨 각이다", "situation": "카톡"}, {"text": "이 순간 완전 도전골든벨급 긴장감", "situation": "SNS 댓글"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 1999,
  source_work_year = null,
  content_reviewed_at = $q$2026-12-01T15:27:07.935186+00:00$q$
where short_id = 'zsfh8dr5';

update public.memes set safety_reviewed_at = null where short_id = 'zsfh8dr5';

update public.meme_media r set review_state = 'approved', reviewer_note = 'auto: 제목 일치' from public.memes m, public.media_sources v
 where m.id = r.meme_id and v.id = r.source_id and m.short_id = 'm9qmrhxz' and v.external_id = 'IR3nlASAtk8';

update public.meme_sources set title = null where id in (
  '8ea89844-44a7-41bd-b8cf-85a438e2f6d9',
  'fc21e897-6a25-484a-8e15-5bd37c54f72e',
  '93bc1598-2180-424f-8c35-4f7c70be9269',
  'b1017b3d-420a-4fe4-b657-932c50faa423',
  '404748b9-249c-421b-bb44-c8711a61333f',
  '6f4f0274-af97-4648-a72c-966a67f11a3c',
  'defca382-b384-49e9-a794-fb7cf2db129a',
  'c11bf40e-f4b2-4e36-a581-91ff172c6845',
  '33d33869-373c-4045-a5ad-430b55f2a342',
  '386abe2c-fa9a-42b1-b20c-fd2904e9321c',
  '3188d521-8fbd-4caa-95b6-0344a7c3bb73',
  'b9e947e9-0f20-4a53-ade9-e00c63049725',
  'f37aad7a-0d90-4375-8dab-5e9f771f5fcb',
  'eb054545-dd26-4cd4-9f0a-f3f9067b8069',
  'fccbe9ac-5180-4b48-9804-3b9e63f0ffbc',
  '0dff2743-074b-4517-84cc-24b0992d88aa',
  '76ba42c4-bd3c-4724-9882-b847482497ca',
  '24a2de85-800b-4d50-8173-ea8f9098473a',
  '4504d9c3-f5cf-4b3c-be9d-4098f8adf8c7',
  '82e2961d-e8bd-417e-8261-2ccee27c8b05',
  '8bc69650-121f-4854-aade-919deab6bc65',
  'f3794529-a654-46ae-b42a-f28a432e6550',
  '3b2fea38-565b-4c4d-b455-85381ed6a3c7',
  '26355734-3f27-4a66-a702-2fea1e78ed95',
  'feef1ca6-faa2-4163-9f70-34ba0fcfe0fc',
  '3e248a0e-9ce3-4880-9e48-a913356a1bf5',
  '2c2b76e5-0c61-464f-b9d7-911546c4ab86',
  '97aa9f5e-9a98-497c-91fb-71c115472682',
  'acca8f91-a4dd-447a-93dd-49e66b9ae702',
  '1751add6-1cdb-479b-9944-e016ddd78011',
  'c03f8d94-99ee-4e8b-84e2-a282065dcc91',
  '2e0f21f8-4623-4bf5-a7c7-2116a4249dd2',
  '5f5ac470-3d5e-4ae5-bca0-cdebff837a42',
  'a120c8c4-20b8-4172-aeab-5ad1ce8b495f',
  '0fc495de-039f-46d4-83a1-496fcf99bb6c',
  'e29facd6-4705-4636-a47e-ca30f6d3981d',
  'a633c11f-804a-4178-8104-04f6988aff84',
  '17cdc6cf-12ac-41da-b49b-900135ff6a53',
  'a03e4624-e13e-4f1b-bdbf-f8f939aa2d98',
  'e41576f5-4d3a-4de9-b031-281482219691',
  'e95ac5be-7fbf-4d97-8c0d-71262f2db11c',
  '542b90ee-3a06-4ad6-9d11-04ae47e7bb73',
  'aa9c642d-1306-45b8-b92d-7b6aaffc6fbf',
  '026530cb-769c-441c-aafe-9d93ef9c5ee2',
  'f2b96cc4-7b74-4bc0-af65-dcd393eed4ee',
  '4273aa4b-b483-4dae-9a9c-50be1d2991f1',
  'adb77fcb-f7e8-4394-9472-df9b4817661c',
  '838b9ec9-966b-4d3c-9618-78aa931acbef',
  '64e11b88-da2a-40f3-ad28-6f8a26da8d36',
  '974d7fe9-5f2c-4d28-a72a-5e35b4496dc9',
  '1fa9a5ef-984a-49d0-af02-1842da12e51e',
  '7a8f0da2-4d06-43dd-9cfa-87ff660c3339',
  'f144edd7-3889-459d-904f-019903e61e77',
  '669704e4-98b0-4d8c-9929-498e56948c7d',
  'ff74ad38-33a6-4ae9-9bc3-d5eb3f0b3222',
  '11892431-67c2-4f0a-b0f5-788aac846a58',
  'f2701a32-d212-4cec-a5ee-88274aee622a',
  '3077e3fe-45ca-4d9d-8745-df106a291ace',
  '5d5b9d97-c183-4393-9a99-e750f3c2be32',
  'b4fea15d-6271-4c28-94f1-b54e07e8e495',
  'b1833c7d-b030-41cd-b99d-55899e6cb428',
  'f6648c32-99c6-458c-9b9c-e5f1112ce2f3',
  '3ea1fedc-0a79-48b6-bf5e-846106bf92b8',
  '2c14f562-bdf7-4bdc-85ae-19d8d7cd29df',
  'a241b837-e52e-41ce-b3dc-ebb415d45d1f',
  '16b887e3-8eb2-4d2a-a326-ca3ccaa33893',
  'fecca5f6-8827-47c7-9d21-09d9e30a263d',
  '728cb748-bf2f-46c3-ac7b-094ddbdd58fa',
  'aea89b1d-b8c2-4002-8bfb-56a1bca497f0',
  '80f0f774-9cb0-4497-af95-7853b31de994',
  'ea90d1f4-af87-4bb7-80b6-e6aab2b28db0');
